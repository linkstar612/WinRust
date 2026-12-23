//! topbar: the programs that use a microphone right now, out of the record Windows keeps for its privacy settings. Explorer's tray
//! has a symbol for it; the StartAllBack look shows it too.

use super::*;
use winrust_common::{proc, reg};

const RECORD: &str = r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone";
pub(crate) const CHANGED: u32 = WM_APP + 45; // another program uses it, or none does any more

static USERS: Mutex<Vec<String>> = Mutex::new(Vec::new()); // their exes, or package family names

pub(crate) fn in_use() -> bool {
    USERS.lock().is_ok_and(|u| !u.is_empty())
}

/// What they are called, for the tip.
pub(crate) fn names() -> String {
    let users = USERS.lock().map(|u| u.clone()).unwrap_or_default();
    let store = if users.iter().any(|u| !u.contains('\\')) { winrust_common::apps::apps_folder() } else { vec![] };
    let mut names: Vec<String> = users
        .iter()
        .map(|u| {
            if u.contains('\\') {
                return unsafe { mac::app_name(u) };
            }
            let of_package = |id: &str| id.split_once('!').is_some_and(|p| p.0.eq_ignore_ascii_case(u));
            store.iter().find(|a| of_package(&a.1)).map_or_else(|| u.split('_').next().unwrap_or(u).to_string(), |a| a.0.clone())
        })
        .collect();
    names.sort();
    names.dedup();
    names.join(", ")
}

/// Follows the record from the first call on, with a thread that sleeps until Windows writes to it.
pub(crate) fn watch() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| _ = std::thread::spawn(|| unsafe { follow() }));
}

unsafe fn follow() {
    use windows_sys::Win32::System::{Registry::{HKEY_CURRENT_USER, KEY_READ, REG_NOTIFY_CHANGE_LAST_SET, REG_NOTIFY_CHANGE_NAME, RegNotifyChangeKeyValue, RegOpenKeyExW}, Threading::{CreateEventW, INFINITE, WaitForSingleObject}};
    let mut key = null_mut();
    while RegOpenKeyExW(HKEY_CURRENT_USER, wide(RECORD).as_ptr(), 0, KEY_READ, &mut key) != 0 {
        std::thread::sleep(std::time::Duration::from_secs(60)); // a new account has none before its first program asks
    }
    let written = CreateEventW(null(), 0, 0, null());
    loop {
        // asked for before the record is read: what is written meanwhile wakes the next round
        if RegNotifyChangeKeyValue(key, 1, REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET, written, 1) != 0 {
            return;
        }
        let now = users();
        let changed = USERS.lock().is_ok_and(|mut was| std::mem::replace(&mut *was, now.clone()) != now);
        if changed {
            PostMessageW(BAR.load(Relaxed) as HWND, CHANGED, 0, 0);
        }
        WaitForSingleObject(written, INFINITE);
        std::thread::sleep(std::time::Duration::from_millis(150)); // Windows writes several values for one start
    }
}

/// Whether the record of one program has a start and no end, that start being after `boot` (a crash or a power cut leaves one open).
fn open_since(values: &[(String, u32, Vec<u8>)], boot: u64) -> bool {
    let time = |name: &str| values.iter().find(|v| v.0.eq_ignore_ascii_case(name)).and_then(|v| v.2.as_slice().try_into().ok()).map(u64::from_le_bytes);
    time("LastUsedTimeStop") == Some(0) && time("LastUsedTimeStart").is_some_and(|start| start > boot)
}

fn users() -> Vec<String> {
    use windows_sys::Win32::{Foundation::FILETIME, System::SystemInformation::{GetSystemTimeAsFileTime, GetTickCount64}};
    let mut now = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let up = unsafe { GetSystemTimeAsFileTime(&mut now); GetTickCount64() * 10_000 };
    let boot = (u64::from(now.dwHighDateTime) << 32 | u64::from(now.dwLowDateTime)).saturating_sub(up);
    let root = format!(r"HKCU\{RECORD}");
    let mut v: Vec<String> = reg::subkeys(&root).into_iter().filter(|family| open_since(&reg::values(&format!(r"{root}\{family}")), boot)).collect();
    // any other program is there by its path, with # for \. An update that replaced a program while it was recording left its old
    // path behind as if it still did, so the program has to run
    let plain = format!(r"{root}\NonPackaged");
    let open: Vec<String> = reg::subkeys(&plain).into_iter().filter(|name| open_since(&reg::values(&format!(r"{plain}\{name}")), boot)).map(|name| name.replace('#', r"\")).collect();
    if !open.is_empty() {
        let running = proc::list();
        let runs = |path: &String| {
            let exe = path.rsplit('\\').next().unwrap_or(path);
            running.iter().any(|(pid, name)| name.eq_ignore_ascii_case(exe) && proc::exe_path(*pid).is_none_or(|p| p.eq_ignore_ascii_case(path)))
        };
        v.extend(open.into_iter().filter(runs));
    }
    v.sort();
    v
}

#[test]
fn a_program_records_from_its_start_to_its_end() {
    let record = |start: u64, stop: Option<u64>| {
        let mut v = vec![("Value".to_string(), 1, vec![]), ("LastUsedTimeStart".to_string(), 11, start.to_le_bytes().to_vec())];
        v.extend(stop.map(|s| ("LastUsedTimeStop".to_string(), 11, s.to_le_bytes().to_vec())));
        v
    };
    assert!(open_since(&record(500, Some(0)), 100));
    assert!(!open_since(&record(500, Some(700)), 100), "it has stopped");
    assert!(!open_since(&record(50, Some(0)), 100), "left open before the last boot");
    assert!(!open_since(&record(500, None), 100));
    assert!(!open_since(&[], 100));
}
