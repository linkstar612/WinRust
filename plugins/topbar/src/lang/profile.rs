//! Several Chinese text services can share a single HKL. Keep the TSF identity
//! separate from both the layout and the IME's native/alphanumeric mode.
use super::*;
use windows::Win32::UI::TextServices::*;
use windows_core::GUID;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Profile {
    lang: u16,
    class: GUID,
    id: GUID,
}

thread_local! {
    // The bar's STA pumps the activation notifications. The IMM worker does not.
    static MANAGER: Option<ITfInputProcessorProfileMgr> = unsafe {
        CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER).ok()
    };
    static CURRENT: RefCell<Option<Indicator>> = const { RefCell::new(None) };
}

impl Profile {
    fn from_tip(p: &TF_INPUTPROCESSORPROFILE, lang: u16) -> Option<Self> {
        (p.langid == lang && p.dwProfileType == TF_PROFILETYPE_INPUTPROCESSOR && p.catid == GUID_TFCAT_TIP_KEYBOARD)
            .then_some(Self { lang, class: p.clsid, id: p.guidProfile })
    }

    pub(super) unsafe fn activate(self) {
        MANAGER.with(|mgr| {
            if let Some(mgr) = mgr {
                let _ = mgr.ActivateProfile(TF_PROFILETYPE_INPUTPROCESSOR, self.lang, &self.class, &self.id,
                    Default::default(), TF_IPPMF_FORSESSION | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE);
            }
        });
    }

    pub(super) unsafe fn name(self) -> String {
        MANAGER.with(|mgr| {
            let profiles = mgr.as_ref()?.cast::<ITfInputProcessorProfiles>().ok()?;
            profiles.GetLanguageProfileDescription(&self.class, self.lang, &self.id).ok().map(|s| s.to_string())
        }).filter(|s| !s.is_empty()).unwrap_or_else(|| lang_short_of(self.lang.into()))
    }

    /// Its icon, or another one out of the same file.
    unsafe fn icon(self, other: Option<i32>) -> HICON {
        use winrust_common::reg::{get_dword, get_text};
        let key = format!(r"HKLM\SOFTWARE\Microsoft\CTF\TIP\{{{:?}}}\LanguageProfile\0x{:08x}\{{{:?}}}", self.class, self.lang, self.id);
        let Some(path) = get_text(&key, "IconFile") else { return null_mut() };
        // Negative indices denote resource IDs.
        let index = other.unwrap_or_else(|| get_dword(&key, "IconIndex").unwrap_or(0) as i32);
        let mut icon = null_mut();
        ExtractIconExW(wide(&path).as_ptr(), index, null_mut(), &mut icon, 1);
        icon
    }
}

pub(super) unsafe fn active(layout: HKL) -> Option<Profile> {
    if !has_modes(layout) { return None }
    let lang = layout as u16;
    MANAGER.with(|mgr| {
        let mgr = mgr.as_ref()?;
        let mut p = TF_INPUTPROCESSORPROFILE::default();
        if mgr.GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut p).is_ok() && p.langid == lang {
            return Profile::from_tip(&p, lang);
        }
        // only the window in front went to this language, the bar's thread is still in another: the method Windows starts for it
        let (mut class, mut id) = (GUID::zeroed(), GUID::zeroed());
        mgr.cast::<ITfInputProcessorProfiles>().ok()?.GetDefaultLanguageProfile(lang, &GUID_TFCAT_TIP_KEYBOARD, &mut class, &mut id).ok()?;
        (class != GUID::zeroed()).then_some(Profile { lang, class, id })
    })
}

pub(super) unsafe fn enabled(lang: u16) -> Vec<Profile> {
    let mut tips = Vec::new();
    MANAGER.with(|mgr| {
        let Some(list) = mgr.as_ref().and_then(|m| m.EnumProfiles(lang).ok()) else { return };
        let mut row = [TF_INPUTPROCESSORPROFILE::default()];
        let mut fetched = 0;
        while list.Next(&mut row, &mut fetched).is_ok() && fetched == 1 {
            if row[0].dwFlags & TF_IPP_FLAG_ENABLED != 0 && let Some(tip) = Profile::from_tip(&row[0], lang) {
                tips.push(tip);
            }
        }
    });
    tips
}

struct Indicator {
    tip: Profile,
    name: String,
    icon: HICON,
    letter: (i32, HICON), // the picture of the mode shown last, and its place in the file
}

impl Drop for Indicator {
    fn drop(&mut self) {
        for icon in [self.icon, self.letter.1] {
            if !icon.is_null() { unsafe { DestroyIcon(icon); } }
        }
    }
}

const GOOGLE_JAPANESE: GUID = GUID::from_u128(0xd5a86fd5_5308_47ea_ad16_9c4eb160ec3c);

/// Where the file of Google Japanese Input's icon has the white letter it shows for a mode.
fn picture(mode: &str) -> Option<i32> {
    Some(match mode { "あ" => 1, "A" => 8, "カ" => 9, "_A" => 10, "Ａ" => 11, "ｶ" => 12, _ => return None })
}

pub(super) unsafe fn update(layout: HKL) -> bool {
    let tip = active(layout);
    if CURRENT.with_borrow(|old| old.as_ref().map(|i| i.tip)) == tip { return false }
    CURRENT.set(tip.map(|tip| Indicator { tip, name: tip.name(), icon: tip.icon(None), letter: (0, null_mut()) }));
    true
}

pub(crate) fn current_name() -> String {
    CURRENT.with_borrow(|i| i.as_ref().map(|i| i.name.clone())).unwrap_or_else(|| unsafe { layout_names(layouts().1).0 })
}

pub(crate) fn has_icon() -> bool {
    CURRENT.with_borrow(|i| i.as_ref().is_some_and(|i| !i.icon.is_null()))
}

pub(crate) unsafe fn paint_language(dc: HDC, mut rc: RECT, color: u32) {
    let icon = CURRENT.with_borrow(|i| i.as_ref().map_or(null_mut(), |i| i.icon));
    LANG_LABEL.with_borrow(|label| {
        let label = if mac() { shelf::short_lang(label) } else { label.clone() };
        if !icon.is_null() {
            let mode = matches!(label.as_str(), "中" | "英");
            let size = sc(16).min(rc.bottom - rc.top).min(rc.right - rc.left);
            let x = rc.left + (rc.right - rc.left - size - if mode { sc(16) } else { 0 }).max(0) / 2;
            DrawIconEx(dc, x, (rc.top + rc.bottom - size) / 2, icon, size, size, 0, null_mut(), DI_NORMAL);
            if !mode { return }
            rc.left = x + size;
        }
        text(dc, &label, rc, color, DT_CENTER);
    });
}

/// The input method's icon alone, where its mode has a place of its own; without an icon the language's short name.
pub(crate) unsafe fn paint_method(dc: HDC, rc: RECT, color: u32) {
    let icon = CURRENT.with_borrow(|i| i.as_ref().map_or(null_mut(), |i| i.icon));
    if icon.is_null() {
        let name = if mode().is_some() { layout_names(layouts().1).1 } else { LANG_LABEL.with_borrow(Clone::clone) };
        return text(dc, &name, rc, color, DT_CENTER);
    }
    draw_icon(dc, rc, icon);
}

unsafe fn draw_icon(dc: HDC, rc: RECT, icon: HICON) {
    let size = sc(16);
    DrawIconEx(dc, (rc.left + rc.right - size) / 2, (rc.top + rc.bottom - size) / 2, icon, size, size, 0, null_mut(), DI_NORMAL);
}

/// The mode as the input method itself pictures it. False: no picture of it is known.
pub(crate) unsafe fn paint_mode(dc: HDC, rc: RECT, mode: &str) -> bool {
    CURRENT.with_borrow_mut(|i| {
        let Some(i) = i.as_mut().filter(|i| i.tip.class == GOOGLE_JAPANESE) else { return false };
        let Some(at) = picture(mode) else { return false };
        if i.letter.0 != at {
            if !i.letter.1.is_null() { DestroyIcon(i.letter.1); }
            i.letter = (at, i.tip.icon(Some(at)));
        }
        if !i.letter.1.is_null() { draw_icon(dc, rc, i.letter.1); }
        !i.letter.1.is_null()
    })
}

#[test]
fn keyboard_profiles_are_distinct_even_with_the_same_language_and_class() {
    let mut p = TF_INPUTPROCESSORPROFILE {
        langid: 0x404, dwProfileType: TF_PROFILETYPE_INPUTPROCESSOR,
        catid: GUID_TFCAT_TIP_KEYBOARD, guidProfile: GUID::from_u128(1), ..Default::default()
    };
    let first = Profile::from_tip(&p, 0x404).unwrap();
    p.guidProfile = GUID::from_u128(2);
    assert_ne!(Profile::from_tip(&p, 0x404).unwrap(), first);
    assert_eq!(Profile::from_tip(&p, 0x804), None);
    p.catid = GUID_TFCAT_TIP_SPEECH;
    assert_eq!(Profile::from_tip(&p, 0x404), None);
}
