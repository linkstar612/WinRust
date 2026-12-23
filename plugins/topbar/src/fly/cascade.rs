//! What is in a place of the StartAllBack look's Start, as a menu that opens beside it, and the power menu beside Sign out.
//! Windows' own popup menus, each row drawn here. A folder is read when its menu opens, an icon when its row is drawn.

use super::*;
use windows_sys::Win32::Graphics::Gdi::ExcludeClipRect;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Controls::{DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_SELECTED, ODT_MENU};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, EndMenu, GetMenuItemInfoW, HMENU, MENUINFO, MENUITEMINFOW, MF_GRAYED, MF_OWNERDRAW, MF_POPUP, MIIM_DATA, MIM_BACKGROUND, MIM_STYLE, MNS_NOCHECK,
    MSGF_MENU, SetMenuInfo, SetWindowsHookExW, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_NOANIMATION, TPM_RETURNCMD, TPM_TOPALIGN, TrackPopupMenuEx, UnhookWindowsHookEx, WH_MSGFILTER, WM_INITMENUPOPUP,
    WM_LBUTTONDBLCLK, WM_MEASUREITEM, WM_MENUSELECT,
};

/// What a menu shows.
pub(super) enum Of {
    Folder(String, bool), // a path or a shell address; whether the folders in it open as further menus
    Settings,
    Power,
}

const ROW: i32 = 22;
const SEP: i32 = 8;
const MOST: usize = 400; // rows of one folder

#[derive(Default)]
struct Row {
    label: String,
    path: String,
    glyph: &'static str, // drawn in place of the path's icon
    folder: bool,
    menu: bool, // it opens a further menu
    act: Option<Act>,
    icon: Cell<Option<isize>>,
}

thread_local! {
    static ROWS: RefCell<Vec<Row>> = const { RefCell::new(Vec::new()) };
    static UNREAD: RefCell<Vec<(isize, String)>> = const { RefCell::new(Vec::new()) }; // menus whose folder was not read yet
    static AT: Cell<usize> = const { Cell::new(usize::MAX) }; // the row under the pointer
    static TWICE: Cell<Option<usize>> = const { Cell::new(None) }; // the folder row that was double-clicked
    static FONTS: Cell<[HFONT; 2]> = const { Cell::new([null_mut(); 2]) }; // text, glyphs; null while no menu is open
}

/// Dark frames for this program's menus (uxtheme's unnamed exports 135 and 136, as in rust-explorer).
unsafe fn dark() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let m = LoadLibraryW(wide("uxtheme.dll").as_ptr());
        if m.is_null() {
            return;
        }
        if let Some(f) = GetProcAddress(m, 135usize as *const u8) {
            std::mem::transmute::<unsafe extern "system" fn() -> isize, extern "system" fn(i32) -> i32>(f)(2);
        }
        if let Some(f) = GetProcAddress(m, 136usize as *const u8) {
            std::mem::transmute::<unsafe extern "system" fn() -> isize, extern "system" fn()>(f)();
        }
    });
}

struct Found {
    name: String,
    path: String,
    folder: bool,
}

/// What is in a folder: its folders first, then the rest, each by name.
unsafe fn read(dir: &str) -> Vec<Found> {
    use windows::Win32::{
        System::{Com::CoTaskMemFree, SystemServices::{SFGAO_FILESYSTEM, SFGAO_FOLDER, SFGAO_HIDDEN, SFGAO_STREAM}},
        UI::Shell::{BHID_EnumItems, IEnumShellItems, IShellItem, SHCreateItemFromParsingName, SIGDN, SIGDN_DESKTOPABSOLUTEPARSING, SIGDN_NORMALDISPLAY},
    };
    let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(windows::core::PCWSTR(wide(dir).as_ptr()), None) else { return vec![] };
    let Ok(en) = item.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems) else { return vec![] };
    let mut v = vec![];
    while v.len() < MOST {
        let (mut items, mut got) = ([None], 0u32);
        if en.Next(&mut items, Some(&mut got)).is_err() || got == 0 {
            break;
        }
        let Some(it) = items[0].take() else { break };
        let name = |k: SIGDN| {
            it.GetDisplayName(k).ok().map(|p| {
                let s = p.to_string().unwrap_or_default();
                CoTaskMemFree(Some(p.0 as *const _));
                s
            })
        };
        let is = it.GetAttributes(SFGAO_FOLDER | SFGAO_STREAM | SFGAO_FILESYSTEM | SFGAO_HIDDEN).map_or(0, |a| a.0);
        if is & SFGAO_HIDDEN.0 != 0 {
            continue;
        }
        if let (Some(name), Some(path)) = (name(SIGDN_NORMALDISPLAY), name(SIGDN_DESKTOPABSOLUTEPARSING)) {
            // a zip file is a folder to the shell, and a file (a stream) as well
            v.push(Found { name, path, folder: is & SFGAO_FOLDER.0 != 0 && is & SFGAO_STREAM.0 == 0 && is & SFGAO_FILESYSTEM.0 != 0 });
        }
    }
    sort(&mut v);
    v
}

fn sort(v: &mut [Found]) {
    v.sort_by_cached_key(|f| (!f.folder, f.name.to_lowercase()));
}

unsafe fn set_look(menu: HMENU) {
    // a stock brush: it needs no deleting, and the menus here lie on the style's black
    let info = MENUINFO { cbSize: size_of::<MENUINFO>() as u32, fMask: MIM_BACKGROUND | MIM_STYLE, dwStyle: MNS_NOCHECK, hbrBack: GetStockObject(BLACK_BRUSH) as _, ..zeroed() };
    SetMenuInfo(menu, &info);
}

unsafe fn add(menu: HMENU, row: Row) {
    let sub = row.menu.then(|| {
        let m = CreatePopupMenu();
        set_look(m);
        AppendMenuW(m, MF_OWNERDRAW | MF_GRAYED, 0, usize::MAX as *const u16); // an empty menu would not open; filled when it does
        UNREAD.with_borrow_mut(|u| u.push((m as isize, row.path.clone())));
        m
    });
    let k = ROWS.with_borrow_mut(|v| {
        v.push(row);
        v.len() - 1
    });
    match sub {
        Some(m) => AppendMenuW(menu, MF_OWNERDRAW | MF_POPUP, m as usize, k as *const u16),
        None => AppendMenuW(menu, MF_OWNERDRAW, k + 1, k as *const u16),
    };
}

/// A line between two groups of rows.
unsafe fn add_line(menu: HMENU) {
    let k = ROWS.with_borrow_mut(|v| {
        v.push(Row::default());
        v.len() - 1
    });
    AppendMenuW(menu, MF_OWNERDRAW | MF_GRAYED, 0, k as *const u16);
}

unsafe fn add_folder(menu: HMENU, dir: &str, deeper: bool) {
    let found = read(dir);
    if found.is_empty() {
        let label = t!("(Пусто)", "(Empty)", ja: "(空)", pt: "(Vazio)", zh: "(空)", tw: "(空的)").to_string();
        let k = ROWS.with_borrow_mut(|v| {
            v.push(Row { label, ..Row::default() });
            v.len() - 1
        });
        AppendMenuW(menu, MF_OWNERDRAW | MF_GRAYED, 0, k as *const u16);
        return;
    }
    for f in found {
        add(menu, Row { label: f.name, path: f.path, folder: f.folder, menu: deeper && f.folder, ..Row::default() });
    }
}

/// The pages of Settings StartAllBack lists, by name.
unsafe fn add_settings(menu: HMENU) {
    let mut v = vec![
        ("\u{E776}", t!("Специальные возможности", "Accessibility", ja: "アクセシビリティ", pt: "Acessibilidade", zh: "辅助功能", tw: "協助工具"), "ms-settings:easeofaccess"),
        ("\u{E77B}", t!("Учетные записи", "Accounts", ja: "アカウント", pt: "Contas", zh: "帐户", tw: "帳戶"), "ms-settings:accounts"),
        ("\u{E71D}", t!("Приложения", "Apps", ja: "アプリ", pt: "Aplicativos", zh: "应用", tw: "應用程式"), "ms-settings:appsfeatures"),
        ("\u{E702}", t!("Bluetooth и устройства", "Bluetooth & devices", ja: "Bluetooth とデバイス", pt: "Bluetooth e dispositivos", zh: "蓝牙和其他设备", tw: "藍牙與裝置"), "ms-settings:devices"),
        ("\u{E701}", t!("Сеть и Интернет", "Network & internet", ja: "ネットワークとインターネット", pt: "Rede e Internet", zh: "网络和 Internet", tw: "網路和網際網路"), "ms-settings:network"),
        ("\u{E771}", t!("Персонализация", "Personalization", ja: "個人用設定", pt: "Personalização", zh: "个性化", tw: "個人化"), "ms-settings:personalization"),
        ("\u{EA18}", t!("Конфиденциальность и защита", "Privacy & security", ja: "プライバシーとセキュリティ", pt: "Privacidade e segurança", zh: "隐私和安全性", tw: "隱私權與安全性"), "ms-settings:privacy"),
        ("\u{E7F8}", t!("Система", "System", ja: "システム", pt: "Sistema", zh: "系统", tw: "系統"), "ms-settings:system"),
        ("\u{E775}", t!("Время и язык", "Time & language", ja: "時刻と言語", pt: "Hora e idioma", zh: "时间和语言", tw: "時間與語言"), "ms-settings:dateandtime"),
        ("\u{E895}", t!("Центр обновления Windows", "Windows Update", ja: "Windows Update", pt: "Windows Update", zh: "Windows 更新", tw: "Windows Update"), "ms-settings:windowsupdate"),
    ];
    v.sort_by_cached_key(|x| x.1.to_lowercase());
    for (glyph, label, to) in v {
        add(menu, Row { label: label.into(), path: to.into(), glyph, ..Row::default() });
    }
}

unsafe fn add_power(menu: HMENU) {
    let switch = t!("Сменить пользователя", "Switch user", ja: "ユーザーの切り替え", pt: "Trocar usuário", zh: "切换用户", tw: "切換使用者").to_string();
    add(menu, Row { label: switch, glyph: "\u{E748}", ..Row::default() });
    add_line(menu);
    // lock acts at once, the others ask in Start's strip first
    for p in [0u8, 3, 2, 1, 4] {
        if power_order().contains(&p) {
            add(menu, Row { label: crate::power_verb(p).into(), glyph: power_face(p).0, act: Some(if p == 0 { Act::PowerGo(0) } else { Act::Power(p) }), ..Row::default() });
        }
    }
}

/// Shows the menu beside `rc` (client px of `hw`) and does what was picked. Returns when the menu is gone.
pub(super) unsafe fn run(hw: HWND, rc: RECT, of: Of) {
    if !FONTS.get()[0].is_null() {
        return; // one at a time
    }
    dark();
    let (face, gface) = (wide(ui_face()), wide(winrust_common::style::icon_face()));
    let font = |f: &[u16], px: i32| CreateFontW(-sc(px), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, f.as_ptr());
    FONTS.set([font(&face, 12), font(&gface, 16)]);
    AT.set(usize::MAX);
    TWICE.set(None);
    let menu = CreatePopupMenu();
    set_look(menu);
    let up = matches!(of, Of::Power);
    match &of {
        Of::Folder(dir, deeper) => add_folder(menu, dir, *deeper),
        Of::Settings => add_settings(menu),
        Of::Power => add_power(menu),
    }
    // it covers the last px of the row, and its first row is level with it
    let mut at = POINT { x: rc.right - 1, y: if up { rc.bottom } else { rc.top - 1 } };
    ClientToScreen(hw, &mut at);
    let hook = SetWindowsHookExW(WH_MSGFILTER, Some(filter), null_mut(), GetCurrentThreadId());
    let id = TrackPopupMenuEx(menu, TPM_RETURNCMD | TPM_NOANIMATION | TPM_LEFTALIGN | if up { TPM_BOTTOMALIGN } else { TPM_TOPALIGN }, at.x, at.y, hw, null());
    UnhookWindowsHookEx(hook);
    DestroyMenu(menu); // the further ones with it
    for f in FONTS.replace([null_mut(); 2]) {
        DeleteObject(f);
    }
    UNREAD.with_borrow_mut(Vec::clear);
    let mut rows = ROWS.take();
    for row in &rows {
        if let Some(ic) = row.icon.get().filter(|ic| *ic != 0) {
            DestroyIcon(ic as HICON);
        }
    }
    let Some(k) = TWICE.take().or((id > 0).then(|| id as usize - 1)).filter(|k| *k < rows.len()) else { return };
    let row = rows.swap_remove(k);
    if let Some(a) = row.act {
        run_act(a, zeroed(), 0);
        if FH.get() == hw {
            InvalidateRect(hw, null(), 0);
        }
    } else if row.path.is_empty() {
        close();
        let _ = Command::new("tsdiscon.exe").creation_flags(NO_WINDOW).spawn(); // the sign-in screen, this session kept
    } else {
        close();
        open_item(&row.path);
    }
}

/// Opens what a row stands for: a file, a folder or a settings page as the bar opens it, an item only the shell knows (a
/// page of the Control Panel) by its place in the shell.
unsafe fn open_item(path: &str) {
    use windows::Win32::UI::Shell::{ILFree, IShellItem, SHCreateItemFromParsingName, SHGetIDListFromObject};
    if !path.starts_with("::") {
        return open(&wide(path));
    }
    let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(windows::core::PCWSTR(wide(path).as_ptr()), None) else { return };
    let Ok(id) = SHGetIDListFromObject(&item) else { return };
    let mut info = SHELLEXECUTEINFOW { cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_INVOKEIDLIST, lpIDList: id as *mut _, nShow: SW_SHOWNORMAL, ..zeroed() };
    ShellExecuteExW(&mut info);
    ILFree(Some(id as *const _));
}

/// A double click on a folder's row opens the folder: a menu by itself only ever shows what is in it.
unsafe extern "system" fn filter(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code == MSGF_MENU as i32 && lp != 0 && (*(lp as *const MSG)).message == WM_LBUTTONDBLCLK {
        let k = AT.get();
        if ROWS.with_borrow(|v| v.get(k).is_some_and(|r| r.folder)) {
            TWICE.set(Some(k));
            EndMenu();
            return 1;
        }
    }
    CallNextHookEx(null_mut(), code, wp, lp)
}

/// The menu's messages to the panel. None: not one of them.
pub(super) unsafe fn message(msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    if FONTS.get()[0].is_null() {
        return None;
    }
    match msg {
        WM_INITMENUPOPUP => {
            let menu = wp as HMENU;
            let dir = UNREAD.with_borrow_mut(|u| u.iter().position(|x| x.0 == menu as isize).map(|i| u.swap_remove(i).1));
            if let Some(dir) = dir {
                windows_sys::Win32::UI::WindowsAndMessaging::DeleteMenu(menu, 0, windows_sys::Win32::UI::WindowsAndMessaging::MF_BYPOSITION);
                add_folder(menu, &dir, true);
            }
            Some(0)
        }
        WM_MENUSELECT => {
            let (item, flags) = ((wp & 0xffff) as u32, (wp >> 16) as u32 & 0xffff);
            let mut mi: MENUITEMINFOW = zeroed();
            (mi.cbSize, mi.fMask) = (size_of::<MENUITEMINFOW>() as u32, MIIM_DATA);
            let known = lp != 0 && flags != 0xffff && GetMenuItemInfoW(lp as HMENU, item, (flags & MF_POPUP != 0) as i32, &mut mi) != 0;
            AT.set(if known { mi.dwItemData } else { usize::MAX });
            Some(0)
        }
        WM_MEASUREITEM if lp != 0 => {
            let m = &mut *(lp as *mut MEASUREITEMSTRUCT);
            if m.CtlType != ODT_MENU {
                return None;
            }
            let label = ROWS.with_borrow(|v| v.get(m.itemData).map(|r| r.label.clone())).unwrap_or_default();
            let dc = GetDC(null_mut());
            let old = SelectObject(dc, FONTS.get()[0]);
            let w = winrust_common::dwrite::measure_text(dc, &label, 0, DT_SINGLELINE | DT_NOPREFIX).0;
            SelectObject(dc, old);
            ReleaseDC(null_mut(), dc);
            (m.itemWidth, m.itemHeight) = ((w.min(sc(320)) + sc(52)) as u32, sc(if label.is_empty() { SEP } else { ROW }) as u32);
            Some(1)
        }
        WM_DRAWITEM if lp != 0 => {
            let d = &*(lp as *const DRAWITEMSTRUCT);
            if d.CtlType != ODT_MENU {
                return None;
            }
            draw(d);
            Some(1)
        }
        _ => None,
    }
}

unsafe fn draw(d: &DRAWITEMSTRUCT) {
    let (dc, rc, p, [f_txt, f_glyph]) = (d.hDC, d.rcItem, pal(), FONTS.get());
    fill(dc, rc, p.bg, 0);
    ROWS.with_borrow(|rows| {
        let Some(row) = rows.get(d.itemData) else { return };
        if row.label.is_empty() {
            let y = (rc.top + rc.bottom) / 2;
            fill(dc, RECT { left: rc.left + sc(8), top: y, right: rc.right - sc(8), bottom: y + 1 }, p.line, 0);
            return;
        }
        let dead = row.path.is_empty() && row.glyph.is_empty();
        if d.itemState & ODS_SELECTED != 0 && !dead {
            fill(dc, RECT { left: rc.left + sc(2), right: rc.right - sc(2), ..rc }, i18n::style::rgb(36, 36, 36), sc(6));
        }
        SetBkMode(dc, TRANSPARENT as i32);
        let old = SelectObject(dc, f_glyph);
        let box_ = RECT { left: rc.left + sc(3), right: rc.left + sc(21), ..rc };
        if !row.glyph.is_empty() {
            text(dc, row.glyph, box_, p.text, DT_CENTER);
        } else if !row.path.is_empty() {
            let ic = row.icon.get().unwrap_or_else(|| crate::item_icon(&row.path, sc(16)) as isize);
            row.icon.set(Some(ic));
            if ic != 0 {
                crate::mac::draw_icon(dc, ic as HICON, (rc.left + sc(4)) as f32, ((rc.top + rc.bottom - sc(16)) / 2) as f32, sc(16) as f32, 0.0);
            }
        }
        SelectObject(dc, f_txt);
        text(dc, &row.label, RECT { left: rc.left + sc(25), right: rc.right - sc(20), ..rc }, if dead { p.dim } else { p.text }, DT_LEFT);
        if row.menu {
            chevron(dc, rc.right - sc(12), (rc.top + rc.bottom) / 2, sc(4), 90.0, p.text);
        }
        SelectObject(dc, old);
    });
    ExcludeClipRect(dc, rc.left, rc.top, rc.right, rc.bottom); // Windows would draw its own arrow over ours
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_come_first_and_each_kind_goes_by_name() {
        let f = |name: &str, folder: bool| Found { name: name.into(), path: name.into(), folder };
        let mut v = vec![f("page.html", false), f("beta", true), f("Notes.txt", false), f("Alpha", true)];
        sort(&mut v);
        assert_eq!(v.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["Alpha", "beta", "Notes.txt", "page.html"]);
    }
}
