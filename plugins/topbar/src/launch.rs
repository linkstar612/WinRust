//! topbar: starting our other programs and media keys.
//! (split out of main.rs; shares its items through `super::*`).

use super::*;

/// The junk remover (purge, installed on request): lists what it would delete and asks for YES in its own elevated console.
pub(crate) fn purge_installed() -> bool {
    std::env::var_os("ProgramFiles").is_some_and(|pf| PathBuf::from(pf).join(r"purge\purge.exe").is_file())
}

pub(super) unsafe fn open_purge() {
    if let Some(pf) = std::env::var_os("ProgramFiles") {
        let exe = PathBuf::from(pf).join(r"purge\purge.exe");
        ShellExecuteW(null_mut(), wide("runas").as_ptr(), wide(&exe.to_string_lossy()).as_ptr(), wide("--ask").as_ptr(), null(), SW_SHOWNORMAL);
    }
}

pub(super) unsafe fn open_cleaner() {
    let Some(pf) = std::env::var_os("ProgramFiles") else { return };
    let exe = PathBuf::from(pf).join(r"rtaskmgr\rs-du.exe");
    if exe.is_file() {
        ShellExecuteW(null_mut(), wide("runas").as_ptr(), wide(&exe.to_string_lossy()).as_ptr(), wide("C: --clean --ask").as_ptr(), null(), SW_SHOWNORMAL);
    }
}

pub(super) unsafe extern "system" fn find_launcher(h: HWND, lp: LPARAM) -> i32 {
    let mut cls = [0u16; 32];
    let n = GetClassNameW(h, cls.as_mut_ptr(), 32).max(0) as usize;
    if String::from_utf16_lossy(&cls[..n]) == "rs_launcher" {
        *(lp as *mut HWND) = h;
        return 0;
    }
    1
}

/// Asks the running rs-launcher to show itself by sending the message its Alt+Space hotkey produces.
/// Faking the key presses did not reliably reach it from this (elevated) process. false = it is not running.
pub(super) unsafe fn open_launcher() -> bool {
    let mut h: HWND = null_mut();
    EnumWindows(Some(find_launcher), &mut h as *mut _ as LPARAM);
    if h.is_null() {
        return false;
    }
    AllowSetForegroundWindow(u32::MAX); // else no focus, so no click-outside close (#292)
    PostMessageW(h, WM_HOTKEY, 1, (MOD_ALT | MOD_NOREPEAT) as isize | ((VK_SPACE as isize) << 16));
    true
}

/// Opens Windows Terminal when its app execution alias exists, falling back to PowerShell.
pub(crate) unsafe fn open_terminal() {
    open_terminal_as("open");
}

/// Windows Terminal (true), or without it PowerShell.
pub(crate) fn terminal() -> (String, bool) {
    let wt = std::env::var_os("LOCALAPPDATA")
        .map(|b| PathBuf::from(b).join(r"Microsoft\WindowsApps\wt.exe"))
        .filter(|p| std::fs::symlink_metadata(p).is_ok_and(|m| !m.is_dir())); // an app alias: is_file() cannot follow it
    match wt {
        Some(p) => (p.to_string_lossy().into_owned(), true),
        None => (std::env::var_os("SystemRoot")
            .map(|r| PathBuf::from(r).join(r"System32\WindowsPowerShell\v1.0\powershell.exe").to_string_lossy().into_owned())
            .unwrap_or_else(|| "powershell.exe".into()), false),
    }
}

/// The terminal in a folder.
pub(crate) fn terminal_in(dir: &str) {
    let (target, wt) = terminal();
    let mut c = Command::new(target);
    if wt {
        c.args(["-d", dir]);
    }
    let _ = c.current_dir(dir).spawn();
}

/// The shell's sheet of a file or folder. The file manager shows it in a program of its own: what other programs add to the sheet
/// is loaded with it, and would stay in the bar.
pub(crate) unsafe fn show_properties(path: &str) {
    let beside = || std::env::current_exe().ok().map(|p| p.with_file_name("rust-explorer.exe")).filter(|p| p.is_file());
    if i18n::file_manager().or_else(beside).is_some_and(|exe| Command::new(exe).args(["--properties", path]).spawn().is_ok()) {
        return;
    }
    use windows_sys::Win32::UI::Shell::{SEE_MASK_INVOKEIDLIST, SHELLEXECUTEINFOW, ShellExecuteExW};
    let (verb, file) = (wide("properties"), wide(path));
    let mut info = SHELLEXECUTEINFOW { cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_INVOKEIDLIST, lpVerb: verb.as_ptr(), lpFile: file.as_ptr(), nShow: SW_SHOWNORMAL, ..zeroed() };
    ShellExecuteExW(&mut info);
}

unsafe fn open_terminal_as(verb: &str) {
    let (target, _) = terminal();
    if verb == "open" {
        return open(&wide(&target));
    }
    ShellExecuteW(null_mut(), wide(verb).as_ptr(), wide(&target).as_ptr(), null(), null(), SW_SHOWNORMAL);
}

/// Right-click menu of the Start button (Win+X): opens at screen x `cx`.
pub(super) unsafe fn start_menu(cx: i32) {
    let (mut items, mut targets, mut letters) = (Vec::new(), Vec::new(), Vec::new());
    let hibernate = winrust_common::power::can_hibernate();
    if fly::look_rows() {
        for (it, to, key) in look_tools(hibernate) {
            items.push(it);
            targets.push(to);
            letters.push(key);
        }
        fly::menu(cx, None, items, move |i| if let Some(&to) = targets.get(i) { run_tool(to, false) });
        return fly::menu_letters(letters);
    }
    let update = crate::mac() && crate::mac::update_waits(); // a Windows update waits for the restart (the macOS style)
    for ((i, (ru, en, ja, pt, zh, to)), k) in WINX_TOOLS.iter().chain(WINX_POWER.iter()).enumerate().zip(WINX_KEYS) {
        if *to == "!hibernate" && !hibernate {
            continue; // switched off in Windows: the item would do nothing (#458)
        }
        let it = match *to {
            "!restart" if update => fly::MItem::new(t!("Обновить и перезагрузить", "Update and restart", tw: "更新並重新啟動", zh: "更新并重启", uk: "Оновити та перезавантажити")),
            "!shutdown" if update => fly::MItem::new(t!("Обновить и выключить", "Update and shut down", tw: "更新並關機", zh: "更新并关机", uk: "Оновити та завершити роботу")),
            _ => fly::MItem::new(winrust_common::tables::extra(en, t!(*ru, *en, ja: *ja, pt: *pt, zh: *zh))),
        };
        items.push(if i == WINX_TOOLS.len() { it.sep() } else { it });
        targets.push(*to);
        letters.push(k);
    }
    let head = (null_mut(), "\u{E700}", t!("Пуск", "Start", ja: "開始", pt: "Iniciar", zh: "启动", es: "Iniciar", fr: "Démarrer", tr: "Başlat", tw: "開始", uk: "Пуск").to_string(), String::new());
    fly::menu(cx, Some(head), items, move |i| if let Some(&to) = targets.get(i) { run_tool(to, update) });
    fly::menu_keys(letters);
}

/// What an entry of that menu does. `update`: a Windows update waits for the restart.
unsafe fn run_tool(to: &str, update: bool) {
    let quiet = |c: &mut Command| { let _ = c.creation_flags(NO_WINDOW).spawn(); };
    match to {
        "!term" => open_terminal(),
        "!admin" => open_terminal_as("runas"),
        "!search" => fly::toggle(fly::Kind::Start),
        "!props" => bar_settings(),
        "!switch" => quiet(&mut Command::new("tsdiscon.exe")), // the sign-in screen, this session kept
        "!signout" => if ask_power(5) { let _ = winrust_common::power::Action::SignOut.run(); },
        "!run" => run_box(),
        "!desktop" => winrust_common::desktop::toggle(),
        "!taskview" => keys(&[VK_LWIN, VK_TAB]), // virtual desktops (#83)
        "!lock" => if sab::on() || ask_power(0) { quiet(Command::new("rundll32.exe").args(["user32.dll,LockWorkStation"])) },
        "!sleep" => if ask_power(1) { fly::sleep_now() },
        "!hibernate" => if ask_power(4) { quiet(Command::new("shutdown").arg("/h")) },
        "!restart" => if ask_power(2) && !(update && crate::mac::power_with_update(true)) { quiet(Command::new("shutdown").args(winrust_common::power::Action::Restart.shutdown_args().unwrap_or(&["/r", "/t", "0"]))) },
        "!shutdown" => if ask_power(3) && !(update && crate::mac::power_with_update(false)) { quiet(Command::new("shutdown").args(winrust_common::power::Action::ShutDown.shutdown_args().unwrap_or(&["/s", "/t", "0"]))) },
        _ => open(&wide(to)),
    }
}

/// What the entry for `to` is called, and the letter that picks it.
pub(super) fn tool(to: &str) -> (String, &'static str) {
    let k = WINX_TOOLS.iter().position(|t| t.5 == to).unwrap_or_default();
    let (ru, en, ja, pt, zh, _) = WINX_TOOLS[k];
    (winrust_common::tables::extra(en, t!(ru, en, ja: ja, pt: pt, zh: zh)).to_string(), WINX_KEYS[k])
}

/// The same menu as StartAllBack has it: Windows' entries in its order, the ways out in a further menu. Each with what it does and
/// the letter that picks it.
fn look_tools(hibernate: bool) -> Vec<(fly::MItem, &'static str, &'static str)> {
    let named = |to: &'static str| {
        let (name, key) = tool(to);
        (fly::MItem::new(name), to, key)
    };
    let new = |label: &str, to: &'static str, key: &'static str| (fly::MItem::new(label), to, key);
    let gap = |(it, to, key): (fly::MItem, &'static str, &'static str)| (it.sep(), to, key);
    let mut v: Vec<_> = ["ms-settings:appsfeatures", "powercfg.cpl", "eventvwr.msc", "ms-settings:about", "devmgmt.msc", "ms-settings:network", "diskmgmt.msc", "compmgmt.msc"].map(named).into();
    let admin = t!("Windows Terminal (администратор)", "Windows Terminal (Admin)", ja: "Windows Terminal (管理者)", pt: "Windows Terminal (Administrador)", zh: "Windows Terminal（管理员）", tw: "Windows Terminal (系統管理員)");
    v.extend([new("Windows Terminal", "!term", "i"), new(admin, "!admin", "a"), gap(named("taskmgr.exe")), named("ms-settings:"), named("shell:MyComputerFolder")]);
    v.extend([new(t!("Поиск", "Search", ja: "検索", pt: "Pesquisar", zh: "搜索", tw: "搜尋", uk: "Пошук"), "!search", "s"), named("!run")]);
    let (out, to, key) = gap(new(t!("Завершение работы или выход из системы", "Shut down or sign out", ja: "シャットダウンまたはサインアウト", pt: "Desligar ou sair", zh: "关机或注销", tw: "關機或登出"), "", "u"));
    v.push((out.nest(1), to, key));
    let switch = t!("Сменить пользователя", "Switch user", ja: "ユーザーの切り替え", pt: "Trocar usuário", zh: "切换用户", tw: "切換使用者");
    let sleep = winrust_common::power::can_sleep();
    for (label, to, key, there) in [(switch, "!switch", "w", true), (power_verb(5), "!signout", "i", true), (power_verb(0), "!lock", "l", true), (power_verb(3), "!shutdown", "u", true),
        (power_verb(2), "!restart", "r", true), (power_verb(1), "!sleep", "s", sleep), (power_verb(4), "!hibernate", "h", hibernate)] {
        if there {
            v.push((fly::MItem::new(label).nest(2), to, key));
        }
    }
    v.extend([named("!desktop"), new(fly::properties(), "!props", "r")]);
    v
}

pub(super) unsafe fn open_file_manager(exe: &std::path::Path, new_window: bool) {
    AllowSetForegroundWindow(u32::MAX);
    i18n::files::Target::Default.launch(exe, new_window);
}

/// Extracts the `APPCOMMAND_*` code from a `WM_APPCOMMAND` / `HSHELL_APPCOMMAND` `lParam`.
pub(super) fn appcommand_of(lp: LPARAM) -> u32 {
    (((lp as usize >> 16) & 0xFFFF) & !(FAPPCOMMAND_MASK as usize)) as u32
}

/// Dispatches shell-level media and launch `APPCOMMAND_*` keys when Explorer is not running (#572).
pub(super) unsafe fn handle_appcommand(hwnd: HWND, cmd: u32) -> bool {
    match cmd {
        APPCOMMAND_VOLUME_UP => { crate::popups::request_vol_osd(); PostMessageW(hwnd, VOLKEY, 0, 0); true }
        APPCOMMAND_VOLUME_DOWN => { crate::popups::request_vol_osd(); PostMessageW(hwnd, VOLKEY, 1, 0); true }
        APPCOMMAND_VOLUME_MUTE => { crate::popups::request_vol_osd(); PostMessageW(hwnd, VOLKEY, 2, 0); true }
        APPCOMMAND_MEDIA_PREVIOUSTRACK => { quick::media(0); true }
        APPCOMMAND_MEDIA_PLAY_PAUSE => { quick::media(1); true }
        APPCOMMAND_MEDIA_NEXTTRACK => { quick::media(2); true }
        APPCOMMAND_MEDIA_STOP => { quick::media(3); true }
        APPCOMMAND_MEDIA_PLAY => { quick::media(4); true }
        APPCOMMAND_MEDIA_PAUSE => { quick::media(5); true }
        APPCOMMAND_LAUNCH_APP2 => { open(&wide("calc.exe")); true }
        APPCOMMAND_LAUNCH_APP1 => { open(&wide(winrust_common::THIS_PC)); true }
        APPCOMMAND_LAUNCH_MAIL => { open(&wide("mailto:")); true }
        APPCOMMAND_BROWSER_SEARCH => open_launcher(),
        _ => false,
    }
}
