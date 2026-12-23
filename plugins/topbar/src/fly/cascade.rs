//! What is in a place of the StartAllBack look's Start, as a menu that opens beside it, and the power menu beside Sign out.
//! Windows' own popup menus, each row drawn here. A folder is read when its menu opens, an icon when its row is drawn.

use super::*;
use windows_sys::Win32::Graphics::Gdi::{ExcludeClipRect, GetWindowDC};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Controls::{DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_SELECTED, ODT_MENU};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, EndMenu, EnumThreadWindows, GetMenuItemInfoW, HMENU, MENUINFO, MENUITEMINFOW, MF_GRAYED, MF_OWNERDRAW, MF_POPUP, MF_SEPARATOR, MIIM_DATA, MIM_BACKGROUND,
    MIM_STYLE, MN_GETHMENU, MNS_NOCHECK, SM_CXMENUCHECK,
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
const PAD: i32 = 1; // over the first and under the last row, next to the 3 px of the menu's own edge
const MOST: usize = 400; // rows of one folder

#[derive(Default)]
struct Row {
    label: String,
    path: String,
    glyph: &'static str, // drawn in place of the path's icon
    tint: u32, // that glyph's color, 0: the text's
    pad: bool, // no row, the room at the menu's end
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
    static FONTS: Cell<[HFONT; 3]> = const { Cell::new([null_mut(); 3]) }; // text, glyphs, arrows; null while no menu is open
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
        // some pages of the Control Panel are not for this edition of Windows: those have no name, only their address
        if let (Some(name), Some(path)) = (name(SIGDN_NORMALDISPLAY).filter(|n| !n.starts_with("::{")), name(SIGDN_DESKTOPABSOLUTEPARSING)) {
            let path = address(path);
            // a zip file is a folder to the shell, and a file (a stream) as well
            v.push(Found { name, path, folder: is & SFGAO_FOLDER.0 != 0 && is & SFGAO_STREAM.0 == 0 && is & SFGAO_FILESYSTEM.0 != 0 });
        }
    }
    // Windows 11 leaves this page out of its Control Panel, StartAllBack puts it back in
    if dir.eq_ignore_ascii_case(CONTROL_PANEL) && let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(windows::core::PCWSTR(wide(PERSONALIZATION).as_ptr()), None) && let Ok(p) = item.GetDisplayName(SIGDN_NORMALDISPLAY) {
        let name = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const _));
        if v.iter().all(|f| f.name != name) {
            v.push(Found { name, path: PERSONALIZATION.into(), folder: false });
        }
    }
    sort(&mut v);
    v
}

pub(super) const CONTROL_PANEL: &str = "shell:::{21EC2020-3AEA-1069-A2DD-08002B30309D}";
const PERSONALIZATION: &str = "::{26EE0668-A00A-44D7-9371-BEB064C98683}\\0\\::{ED834ED6-4B5A-4BFE-8F11-A626DCB6A921}";
const FONTS_PAGE: &str = "::{26EE0668-A00A-44D7-9371-BEB064C98683}\\0\\::{BD84B380-8CA2-1069-AB1D-08000948F534}";

/// What opens an entry again. Most give an address that does. An entry of Windows Tools is a program of the shell's Apps folder
/// and gives only its id there; the page for the fonts gives "the Control Panel\Fonts", which the shell does not take back.
fn address(path: String) -> String {
    if path.strip_prefix("::{21EC2020-3AEA-1069-A2DD-08002B30309D}\\").is_some_and(|page| !page.starts_with("::")) {
        return FONTS_PAGE.into();
    }
    let place = path.starts_with("::") || path.starts_with(r"\\") || path.get(1..3) == Some(r":\");
    if place { path } else { format!(r"shell:AppsFolder\{path}") }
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

/// A line between two groups of rows, or the room at a menu's end. As separators the arrow keys pass over them.
unsafe fn add_line(menu: HMENU, pad: bool) {
    let k = ROWS.with_borrow_mut(|v| {
        v.push(Row { pad, ..Row::default() });
        v.len() - 1
    });
    AppendMenuW(menu, MF_OWNERDRAW | MF_SEPARATOR, 0, k as *const u16);
}

unsafe fn add_folder(menu: HMENU, dir: &str, deeper: bool) {
    add_line(menu, true);
    add_found(menu, read(dir), deeper);
    add_line(menu, true);
}

unsafe fn add_found(menu: HMENU, found: Vec<Found>, deeper: bool) {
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

/// The pages of Settings StartAllBack lists, by name, each in the color Settings gives it.
unsafe fn add_settings(menu: HMENU) {
    let rgb = i18n::style::rgb;
    let mut v = vec![
        ("\u{E776}", t!("Специальные возможности", "Accessibility", ja: "アクセシビリティ", pt: "Acessibilidade", zh: "辅助功能", tw: "協助工具"), "ms-settings:easeofaccess", rgb(28, 140, 225)),
        ("\u{E77B}", t!("Учетные записи", "Accounts", ja: "アカウント", pt: "Contas", zh: "帐户", tw: "帳戶"), "ms-settings:accounts", rgb(36, 192, 168)),
        ("\u{E71D}", t!("Приложения", "Apps", ja: "アプリ", pt: "Aplicativos", zh: "应用", tw: "應用程式"), "ms-settings:appsfeatures", rgb(150, 165, 180)),
        ("\u{E702}", t!("Bluetooth и устройства", "Bluetooth & devices", ja: "Bluetooth とデバイス", pt: "Bluetooth e dispositivos", zh: "蓝牙和其他设备", tw: "藍牙與裝置"), "ms-settings:devices", rgb(20, 125, 255)),
        ("\u{E701}", t!("Сеть и Интернет", "Network & internet", ja: "ネットワークとインターネット", pt: "Rede e Internet", zh: "网络和 Internet", tw: "網路和網際網路"), "ms-settings:network", rgb(55, 195, 245)),
        ("\u{E771}", t!("Персонализация", "Personalization", ja: "個人用設定", pt: "Personalização", zh: "个性化", tw: "個人化"), "ms-settings:personalization", rgb(238, 140, 44)),
        ("\u{EA18}", t!("Конфиденциальность и защита", "Privacy & security", ja: "プライバシーとセキュリティ", pt: "Privacidade e segurança", zh: "隐私和安全性", tw: "隱私權與安全性"), "ms-settings:privacy", rgb(196, 199, 210)),
        ("\u{E7F8}", t!("Система", "System", ja: "システム", pt: "Sistema", zh: "系统", tw: "系統"), "ms-settings:system", rgb(48, 188, 218)),
        ("\u{E775}", t!("Время и язык", "Time & language", ja: "時刻と言語", pt: "Hora e idioma", zh: "时间和语言", tw: "時間與語言"), "ms-settings:dateandtime", rgb(48, 172, 208)),
        ("\u{E895}", t!("Центр обновления Windows", "Windows Update", ja: "Windows Update", pt: "Windows Update", zh: "Windows 更新", tw: "Windows Update"), "ms-settings:windowsupdate", rgb(30, 142, 228)),
    ];
    v.sort_by_cached_key(|x| x.1.to_lowercase());
    add_line(menu, true);
    for (glyph, label, to, tint) in v {
        add(menu, Row { label: label.into(), path: to.into(), glyph, tint, ..Row::default() });
    }
    add_line(menu, true);
}

unsafe fn add_power(menu: HMENU) {
    let switch = t!("Сменить пользователя", "Switch user", ja: "ユーザーの切り替え", pt: "Trocar usuário", zh: "切换用户", tw: "切換使用者").to_string();
    add_line(menu, true);
    add(menu, Row { label: switch, glyph: "\u{E748}", ..Row::default() });
    add_line(menu, false);
    // lock acts at once, the others ask in Start's strip first
    for p in [0u8, 3, 2, 1, 4] {
        if power_order().contains(&p) && (p != 1 || winrust_common::power::can_sleep()) {
            add(menu, Row { label: crate::power_verb(p).into(), glyph: power_face(p).0, act: Some(if p == 0 { Act::PowerGo(0) } else { Act::Power(p) }), ..Row::default() });
        }
    }
    add_line(menu, true);
}

/// Shows the menu beside `rc` (client px of `hw`) and does what was picked. Returns when the menu is gone.
pub(super) unsafe fn run(hw: HWND, rc: RECT, of: Of) {
    if !FONTS.get()[0].is_null() {
        return; // one at a time
    }
    dark();
    let (face, gface) = (wide(ui_face()), wide(winrust_common::style::icon_face()));
    let font = |f: &[u16], px: i32| CreateFontW(-sc(px), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, f.as_ptr());
    FONTS.set([font(&face, 12), font(&gface, 16), font(&gface, 13)]);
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
    // it covers the last px of the row; its first row is level with it, or its last one with the button's
    let mut at = POINT { x: rc.right - 1, y: if up { rc.bottom + 1 } else { rc.top - 1 } };
    ClientToScreen(hw, &mut at);
    let hook = SetWindowsHookExW(WH_MSGFILTER, Some(filter), null_mut(), GetCurrentThreadId());
    let id = TrackPopupMenuEx(menu, TPM_RETURNCMD | TPM_NOANIMATION | TPM_LEFTALIGN | if up { TPM_BOTTOMALIGN } else { TPM_TOPALIGN }, at.x, at.y, hw, null());
    UnhookWindowsHookEx(hook);
    DestroyMenu(menu); // the further ones with it
    for f in FONTS.replace([null_mut(); 3]) {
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
/// page of the Control Panel) by its place in the shell. Where that is a folder it opens in Explorer's window: another file manager
/// registered for folders is given a path, and it has none.
pub(super) unsafe fn open_item(path: &str) {
    use windows::Win32::{System::SystemServices::SFGAO_FOLDER, UI::Shell::{ILFree, IShellItem, SHCreateItemFromParsingName, SHGetIDListFromObject}};
    if !path.starts_with("::") && !path.starts_with("search-ms:") {
        return open(&wide(path));
    }
    let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(windows::core::PCWSTR(wide(path).as_ptr()), None) else { return };
    let Ok(id) = SHGetIDListFromObject(&item) else { return };
    let verb = wide("explore"); // as rust-explorer hands such folders to Explorer
    let folder = item.GetAttributes(SFGAO_FOLDER).is_ok_and(|a| a.0 & SFGAO_FOLDER.0 != 0);
    let mut info = SHELLEXECUTEINFOW { cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_INVOKEIDLIST, lpIDList: id as *mut _, nShow: SW_SHOWNORMAL, ..zeroed() };
    if folder {
        (info.lpVerb, info.fMask) = (verb.as_ptr(), info.fMask | SEE_MASK_FLAG_NO_UI);
    }
    if ShellExecuteExW(&mut info) == 0 && folder {
        (info.lpVerb, info.fMask) = (null(), SEE_MASK_INVOKEIDLIST);
        ShellExecuteExW(&mut info);
    }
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
            let (label, pad) = ROWS.with_borrow(|v| v.get(m.itemData).map(|r| (r.label.clone(), r.pad))).unwrap_or_default();
            let dc = GetDC(null_mut());
            let old = SelectObject(dc, FONTS.get()[0]);
            let w = crate::soft::measure(dc, &label, 0, DT_SINGLELINE | DT_NOPREFIX).0;
            SelectObject(dc, old);
            ReleaseDC(null_mut(), dc);
            let extra = GetSystemMetrics(SM_CXMENUCHECK) - 1; // Windows adds this to a row that draws itself
            (m.itemWidth, m.itemHeight) = ((w.min(sc(320)) + sc(51) - extra) as u32, sc(if pad { PAD } else if label.is_empty() { SEP } else { ROW }) as u32);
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

/// The window that shows `menu`.
unsafe fn window_of(menu: HMENU) -> HWND {
    unsafe extern "system" fn look(h: HWND, lp: LPARAM) -> windows_sys::core::BOOL {
        let find = &mut *(lp as *mut (HMENU, HWND));
        let mut class = [0u16; 16];
        let n = GetClassNameW(h, class.as_mut_ptr(), 16).max(0) as usize;
        if String::from_utf16_lossy(&class[..n]) == "#32768" && SendMessageW(h, MN_GETHMENU, 0, 0) == find.0 as isize {
            find.1 = h;
            return 0;
        }
        1
    }
    let mut find: (HMENU, HWND) = (menu, null_mut());
    EnumThreadWindows(GetCurrentThreadId(), Some(look), &mut find as *mut _ as LPARAM);
    find.1
}

/// The menu's edge, 3 px Windows draws itself around the rows: black, with a dark line along it that has round corners.
unsafe fn edge(menu: HMENU) {
    let win = window_of(menu);
    if win.is_null() {
        return;
    }
    let (mut all, mut rows, mut at): (RECT, RECT, POINT) = (zeroed(), zeroed(), zeroed());
    GetWindowRect(win, &mut all);
    GetClientRect(win, &mut rows);
    ClientToScreen(win, &mut at);
    let (x, y, w, h) = (at.x - all.left, at.y - all.top, all.right - all.left, all.bottom - all.top);
    let dc = GetWindowDC(win);
    ExcludeClipRect(dc, x, y, x + rows.right, y + rows.bottom);
    let whole = RECT { left: 0, top: 0, right: w, bottom: h };
    fill(dc, whole, pal().bg, 0);
    fill(dc, whole, i18n::style::rgb(37, 37, 37), sc(8));
    fill(dc, RECT { left: 1, top: 1, right: w - 1, bottom: h - 1 }, pal().bg, sc(6));
    ReleaseDC(win, dc);
}

/// A row, put together off the screen: its text is mixed with what is under it.
unsafe fn draw(d: &DRAWITEMSTRUCT) {
    let (at, w, h) = (d.rcItem, d.rcItem.right - d.rcItem.left, d.rcItem.bottom - d.rcItem.top);
    let (bmp, _) = crate::mac::dib(d.hDC, w, h);
    let dc = CreateCompatibleDC(d.hDC);
    let was = SelectObject(dc, bmp);
    draw_row(dc, RECT { left: 0, top: 0, right: w, bottom: h }, d);
    BitBlt(d.hDC, at.left, at.top, w, h, dc, 0, 0, SRCCOPY);
    SelectObject(dc, was);
    DeleteDC(dc);
    DeleteObject(bmp);
    ExcludeClipRect(d.hDC, at.left, at.top, at.right, at.bottom); // Windows would draw its own arrow over ours
    if ROWS.with_borrow(|rows| rows.get(d.itemData).is_some_and(|r| r.pad)) {
        edge(d.hwndItem as HMENU); // after Windows drew it
    }
}

unsafe fn draw_row(dc: HDC, rc: RECT, d: &DRAWITEMSTRUCT) {
    let (p, [f_txt, f_glyph, f_arrow]) = (pal(), FONTS.get());
    fill(dc, rc, p.bg, 0);
    ROWS.with_borrow(|rows| {
        let Some(row) = rows.get(d.itemData) else { return };
        if row.label.is_empty() {
            if !row.pad {
                let y = (rc.top + rc.bottom - 1) / 2;
                fill(dc, RECT { left: rc.left + sc(1), top: y, right: rc.right - sc(1), bottom: y + 1 }, i18n::style::rgb(20, 20, 20), 0);
            }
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
            text(dc, row.glyph, box_, if row.tint != 0 { row.tint } else { p.text }, DT_CENTER);
        } else if !row.path.is_empty() {
            let ic = row.icon.get().unwrap_or_else(|| icon_of(&row.path));
            row.icon.set(Some(ic));
            if ic != 0 {
                crate::mac::draw_icon(dc, ic as HICON, (rc.left + sc(4)) as f32, ((rc.top + rc.bottom - sc(16)) / 2) as f32, sc(16) as f32, 0.0);
            }
        }
        SelectObject(dc, f_txt);
        text(dc, &row.label, RECT { left: rc.left + sc(25), right: rc.right - sc(20), ..rc }, if dead { p.dim } else { p.text }, DT_LEFT);
        if row.menu {
            SelectObject(dc, f_arrow);
            text(dc, "\u{E76C}", RECT { left: rc.right - sc(16), top: rc.top + sc(4), right: rc.right - sc(1), bottom: rc.top + sc(17) }, p.text, DT_LEFT);
        }
        SelectObject(dc, old);
    });
}

/// The small icon of a path or a shell address: its picture, or for a page without one (Fonts) what the shell's icon list has.
unsafe fn icon_of(path: &str) -> isize {
    use windows::Win32::UI::Shell::{ILFree, SHParseDisplayName};
    use windows_sys::Win32::UI::Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_PIDL, SHGFI_SMALLICON, SHGetFileInfoW};
    let ic = crate::item_icon(path, sc(16));
    if !ic.is_null() {
        return ic as isize;
    }
    let mut id = null_mut();
    if SHParseDisplayName(windows::core::PCWSTR(wide(path).as_ptr()), None, &mut id, 0, None).is_err() || id.is_null() {
        return 0;
    }
    let mut info: SHFILEINFOW = zeroed();
    SHGetFileInfoW(id as *const u16, 0, &mut info, size_of::<SHFILEINFOW>() as u32, SHGFI_PIDL | SHGFI_ICON | SHGFI_SMALLICON);
    ILFree(Some(id as *const _));
    info.hIcon as isize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_has_an_address_that_opens_it() {
        let id = "Microsoft.AutoGenerated.{8ABD94FB-E7D6-84A6-A997-C918EDDE0AE5}";
        assert_eq!(address(id.into()), format!(r"shell:AppsFolder\{id}"));
        assert_eq!(address(r"::{21EC2020-3AEA-1069-A2DD-08002B30309D}\Fonts".into()), FONTS_PAGE);
        assert_eq!(address(r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\msconfig.exe".into()), r"shell:AppsFolder\{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\msconfig.exe");
        for place in [r"C:\Users\me\Documents\a.txt", r"\\server\share\a.txt", PERSONALIZATION, r"::{21EC2020-3AEA-1069-A2DD-08002B30309D}\::{D20EA4E1-3957-11D2-A40B-0C5020524153}"] {
            assert_eq!(address(place.into()), place);
        }
    }

    #[test]
    fn folders_come_first_and_each_kind_goes_by_name() {
        let f = |name: &str, folder: bool| Found { name: name.into(), path: name.into(), folder };
        let mut v = vec![f("page.html", false), f("beta", true), f("Notes.txt", false), f("Alpha", true)];
        sort(&mut v);
        assert_eq!(v.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["Alpha", "beta", "Notes.txt", "page.html"]);
    }
}
