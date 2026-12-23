//! The StartAllBack look's Start: programs at the left, places at the right, a black strip with the search box and Sign
//! out below them, the account's picture over the top edge. The numbers are StartAllBack 3.9's at 100 %, in logical px
//! (lab\reference.ps1 pictures it). win7.rs hands its geometry over to these functions while the look is on.

use super::*;

pub(crate) const W: i32 = 439;
/// The account's picture sticks out of the panel by this much, so the panel stays that far below the screen's edge.
pub(crate) const RISE: i32 = 28;
const ROW: i32 = 22; // a program
const TOP: i32 = 6; // above the first one
const LIST: (i32, i32) = (8, 240); // a program's highlight
const STRIP: (i32, i32) = (240, 255); // the scroll strip
const BACK: i32 = 28; // "Back" under the list
const FOOT: i32 = 48; // the black strip
const HEAD: i32 = 42; // above the first result while something is typed
const HIT: i32 = 28; // from one result to the next
const MORE: i32 = 32; // "See more results" under them
const SIDE: (i32, i32) = (263, 431); // a place's highlight
const SIDE_TOP: i32 = 52;
const SIDE_H: i32 = 33;
const SIDE_ROW: i32 = 35; // from one place to the next
const SPLIT: usize = 6; // a line comes before this place
const OUT: (i32, i32, i32) = (261, 337, 358); // Sign out: its left edge, where its arrow begins, where it ends
const FACE: u32 = i18n::style::rgb(6, 6, 6);
const LIT: u32 = i18n::style::rgb(36, 36, 36);
const LIT_EDGE: u32 = i18n::style::rgb(28, 28, 28);
const RAD: i32 = 8;

/// The places: (icon, what it opens, whether its contents open as a menu beside it). "folder:" is one of the user's own
/// folders, "!" one of the bar's own actions, the rest is opened as it is.
const PLACES: [(&str, &str, bool); 13] = [
    ("\u{EC25}", "folder:Profile", true),
    ("\u{F000}", "folder:Documents", true),
    ("\u{E91B}", "folder:Pictures", true),
    ("\u{EC4F}", "folder:Music", true),
    ("\u{E8B2}", "folder:Videos", true),
    ("\u{E896}", "folder:Downloads", true),
    ("\u{F8A6}", cascade::CONTROL_PANEL, true),
    ("\u{E713}", "ms-settings:", true),
    ("\u{E772}", "shell:::{A8A91A66-3A7D-4424-8D24-04E180695C7A}", false),
    ("\u{E912}", "shell:::{D20EA4E1-3957-11D2-A40B-0C5020524153}", true),
    ("\u{E756}", "!cmd", false),
    ("\u{E737}", "!term", false),
    ("\u{E7EF}", "!run", false),
];
const TERMINAL: usize = 11;

thread_local! {
    static PROGRAMS: Cell<bool> = const { Cell::new(true) }; // the list shows every program, not the pinned ones
    static KEPT: Cell<i32> = const { Cell::new(0) }; // how far that list is scrolled
    static OPENED: Cell<Option<usize>> = const { Cell::new(None) }; // the place whose menu is open
    static CLICK: Cell<(usize, u64, u64)> = const { Cell::new((usize::MAX, 0, 0)) }; // that place, when its menu opened and closed
}

pub(crate) fn on() -> bool {
    style() == i18n::style::Style::Sab
}

fn typed() -> bool {
    QUERY.with_borrow(|q| !q.is_empty())
}

/// Each opening starts on the pinned programs, or on all of them when none is pinned, and with every folder closed.
pub(crate) fn opened() {
    if !on() {
        return;
    }
    PROGRAMS.set(lock_pins().items.is_empty());
    OPENED.set(None);
    if !std::mem::take(&mut *lock_open_group()).is_empty() {
        OPEN_GROUP_GEN.set(OPEN_GROUP_GEN.get().wrapping_add(1));
    }
    back_to_list();
}

/// The list of all programs stands where it was scrolled to, whatever came in between: a search, another page, Start closed.
pub(crate) fn back_to_list() {
    SCROLL_Y.set(if PROGRAMS.get() && !typed() { KEPT.get() } else { 0 });
    clamp_start_scroll(0);
}

pub(crate) fn turn_page() {
    PROGRAMS.set(!PROGRAMS.get());
    back_to_list();
    SEL.set(0);
    CHOSEN.set(false);
}

/// The list's rows: (pinned ones, all of them). It shows one page: the pinned programs, or every program.
pub(crate) fn rows() -> (usize, usize) {
    if typed() || PROGRAMS.get() {
        return (0, filtered().len());
    }
    let n = lock_pins().items.len();
    (n, n)
}

// ---------- where things are ----------

/// The panel's height in the room next to the bar (which keeps 8 px free at both ends).
pub(crate) fn height(room: i32) -> i32 {
    (room - (RISE - 8)).max(1)
}

pub(crate) fn top() -> i32 {
    if typed() { HEAD } else { TOP }
}

pub(crate) fn pitch() -> i32 {
    if typed() { HIT } else { ROW }
}

/// Where the list stands when it is scrolled by `sy`: it moves by whole rows, and the first step takes the room above the first
/// program with it.
pub(crate) fn whole(sy: i32) -> i32 {
    match sy / pitch() {
        0 => 0,
        n => n * pitch() + if typed() { 0 } else { 20 },
    }
}

/// The last of those places, where `over` px of the rows do not fit.
pub(crate) fn end(over: i32) -> i32 {
    if typed() { (over + HIT - 1) / HIT * HIT } else { whole(over) }
}

pub(crate) fn rows_bottom(h: i32) -> i32 {
    if typed() { h - FOOT - MORE } else { h - FOOT - BACK }
}

pub(crate) fn row(i: usize, sy: i32) -> RECT {
    let y = top() + pitch() * i as i32 - sy;
    if typed() { r(20, y, 429, y + 24) } else { r(LIST.0, y, LIST.1, y + ROW) }
}

/// "Back" (or "All Programs") under the list.
fn page_rect(h: i32) -> RECT {
    r(LIST.0, h - FOOT - 24, 253, h - FOOT - 3)
}

/// "See more results", where that row is while something is typed.
fn more_rect(h: i32) -> RECT {
    r(LIST.0, h - FOOT - 28, 253, h - FOOT - 4)
}

fn search_rect(h: i32) -> RECT {
    r(12, h - 36, 249, h - 12)
}

/// The cross in the search box while something is typed.
fn clear_rect(h: i32) -> RECT {
    r(12, h - 36, 38, h - 12)
}

fn place_rect(j: usize) -> RECT {
    let y = SIDE_TOP + SIDE_ROW * j as i32 + if j >= SPLIT { 3 } else { 0 };
    r(SIDE.0, y, SIDE.1, y + SIDE_H)
}

/// How many places fit above the black strip.
fn place_count(h: i32) -> usize {
    (0..PLACES.len()).take_while(|&j| place_rect(j).bottom <= sc(h - FOOT - 4)).count()
}

/// The room of Sign out; the power question's two buttons share it.
pub(crate) fn foot_rect(h: i32) -> RECT {
    r(OUT.0, h - 36, SIDE.1, h - 12)
}

fn out_rects(h: i32) -> (RECT, RECT) {
    (r(OUT.0, h - 36, OUT.1, h - 12), r(OUT.1, h - 36, OUT.2, h - 12))
}

pub(in crate::fly) fn hits(w: i32, h: i32) -> Vec<(RECT, Act)> {
    let mut v = vec![];
    let (pins, all) = rows();
    let sy = SCROLL_Y.get();
    for i in 0..all {
        if let Some(rc) = win7::row_clip(row(i, sy), h) {
            v.push((rc, if i < pins { Act::PinItem(i) } else { Act::App(i - pins) }));
        }
    }
    if typed() {
        v.push((clear_rect(h), Act::ClearQuery));
        v.push((more_rect(h), Act::More));
    } else {
        v.push((page_rect(h), Act::Page));
        v.extend((0..place_count(h)).map(|j| (place_rect(j), Act::Link(j as u8))));
    }
    if asks_power() {
        let (cancel, go) = win7::confirm_rects(w, h);
        v.push((cancel, Act::PowerNo));
        v.push((go, Act::PowerGo(CONFIRM.get() as u8)));
    } else {
        let (out, arrow) = out_rects(h);
        v.push((out, Act::Power(5)));
        v.push((arrow, Act::PowerMenu));
    }
    v
}

// ---------- what the places are and do ----------

fn place_name(j: usize) -> String {
    match j {
        0 => crate::mac::user_name(),
        1 => t!("Документы", "Documents", ja: "ドキュメント", pt: "Documentos", zh: "文档", tw: "文件").into(),
        2 => t!("Изображения", "Pictures", ja: "ピクチャ", pt: "Imagens", zh: "图片", tw: "圖片").into(),
        3 => t!("Музыка", "Music", ja: "ミュージック", pt: "Música", zh: "音乐", tw: "音樂").into(),
        4 => t!("Видео", "Videos", ja: "ビデオ", pt: "Vídeos", zh: "视频", tw: "影片").into(),
        5 => t!("Загрузки", "Downloads", ja: "ダウンロード", pt: "Downloads", zh: "下载", tw: "下載").into(),
        6 => t!("Панель управления", "Control Panel", ja: "コントロール パネル", pt: "Painel de Controle", zh: "控制面板", tw: "控制台").into(),
        7 => t!("Параметры", "Settings", ja: "設定", pt: "Configurações", zh: "设置", tw: "設定").into(),
        8 => t!("Устройства и принтеры", "Devices and Printers", ja: "デバイスとプリンター", pt: "Dispositivos e Impressoras", zh: "设备和打印机", tw: "裝置和印表機").into(),
        9 => windows_tools().into(),
        10 => t!("Командная строка", "Command Prompt", ja: "コマンド プロンプト", pt: "Prompt de Comando", zh: "命令提示符", tw: "命令提示字元").into(),
        11 => t!("Терминал", "Terminal", ja: "ターミナル", pt: "Terminal", zh: "终端", tw: "終端機").into(),
        _ => t!("Выполнить...", "Run...", ja: "ファイル名を指定して実行...", pt: "Executar...", zh: "运行...", tw: "執行...").into(),
    }
}

/// What a place is to the shell: a path, or the address of one of its folders. None for the bar's own actions.
unsafe fn place_path(j: usize) -> Option<String> {
    use windows::Win32::{System::Com::CoTaskMemFree, UI::Shell::{FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music, FOLDERID_Pictures, FOLDERID_Profile, FOLDERID_Videos, KF_FLAG_DEFAULT, SHGetKnownFolderPath}};
    let to = PLACES.get(j)?.1;
    if to == "!cmd" {
        return Some(format!(r"{}\System32\cmd.exe", std::env::var("SystemRoot").ok()?));
    }
    let Some(name) = to.strip_prefix("folder:") else { return (!to.starts_with('!')).then(|| to.to_string()) };
    let id = match name { "Profile" => FOLDERID_Profile, "Documents" => FOLDERID_Documents, "Pictures" => FOLDERID_Pictures, "Music" => FOLDERID_Music, "Videos" => FOLDERID_Videos, _ => FOLDERID_Downloads };
    let p = SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None).ok()?;
    let path = p.to_string().ok();
    CoTaskMemFree(Some(p.0 as *const _));
    path
}

unsafe fn open_place(j: usize) {
    close();
    match PLACES[j].1 {
        "!term" => crate::open_terminal(),
        "!run" => crate::run_box(),
        _ => if let Some(p) = place_path(j) { open(&wide(&p)) },
    }
}

/// A click on a place: its menu opens beside it, a second click right after opens the place itself, a later one closes the
/// menu again. Places without a menu open at once.
pub(crate) unsafe fn place_click(hw: HWND, j: usize) {
    if !PLACES.get(j).is_some_and(|p| p.2) {
        return open_place(j);
    }
    let (last, at, shut) = CLICK.get();
    let now = now_ms();
    if last == j && now.saturating_sub(at) < GetDoubleClickTime() as u64 {
        CLICK.set((usize::MAX, 0, 0));
        return open_place(j);
    }
    if last == j && now.saturating_sub(shut) < 80 {
        return; // this click is what closed it
    }
    CLICK.set((j, now, 0));
    OPENED.set(Some(j));
    RedrawWindow(hw, null(), null_mut(), RDW_INVALIDATE | RDW_UPDATENOW);
    let from = match PLACES[j].1 {
        "ms-settings:" => cascade::Of::Settings,
        _ => cascade::Of::Folder(place_path(j).unwrap_or_default(), j < SPLIT),
    };
    cascade::run(hw, place_rect(j), from);
    OPENED.set(None);
    CLICK.set((j, now, now_ms()));
    if FH.get() == hw {
        InvalidateRect(hw, null(), 0);
    }
}

/// What an entry of a right-click menu inside Start does.
#[derive(Clone, Copy)]
enum Entry { Click, Place(usize), Admin, Folder, Reveal, Terminal, Bar, Pin, Properties }

/// A right click on a program, a folder or a place. StartAllBack has the shell's own menu there, with all that other programs have added
/// to it. These are the shell's entries that make sense in Start, so that the bar does not load those programs' parts.
pub(in crate::fly) unsafe fn right_click(hw: HWND, act: Act, x: i32, y: i32) {
    let path = match act {
        Act::App(i) => filtered().get(i).and_then(|&ai| lock_apps().get(ai).map(|a| a.path_str.clone())),
        Act::PinItem(i) => lock_pins().items.get(i).and_then(|it| if let crate::start_pins::StartItem::App(p) = it { Some(p.clone()) } else { None }),
        Act::Link(j) => Some(place_path(j as usize).unwrap_or_default()),
        _ => None,
    };
    let Some(path) = path else { return };
    let group = path.strip_prefix(GROUP);
    let dir = match group {
        Some(g) => group_dir(g),
        None => Some(path.clone()).filter(|p| matches!(act, Act::Link(_)) && std::path::Path::new(p).is_dir()),
    };
    let admin = if group.is_none() && !matches!(act, Act::Link(_)) { elevated(&path) } else { None };
    let opens = t!("Открыть", "Open", ja: "開く", pt: "Abrir", zh: "打开", es: "Abrir", de: "Öffnen", fr: "Ouvrir", tr: "Aç", tw: "開啟", ko: "열기", uk: "Відкрити");
    let mut rows: Vec<((String, bool, String), Entry)> = vec![];
    let mut add = |label: &str, line: bool, icon: &str, entry: Entry| rows.push(((label.to_string(), line, icon.to_string()), entry));
    if let Some(g) = group {
        let shut = !crate::fly::start::is_open(&lock_open_group(), g);
        add(if shut { t!("Развернуть", "Expand", ja: "展開", pt: "Expandir", zh: "展开", tw: "展開", uk: "Розгорнути") } else { t!("Свернуть", "Collapse", ja: "折りたたむ", pt: "Recolher", zh: "折叠", tw: "摺疊", uk: "Згорнути") }, false, "", Entry::Click);
    } else if let Act::Link(j) = act {
        add(opens, false, "", Entry::Place(j as usize));
    } else {
        add(opens, false, "", Entry::Click);
        if admin.is_some() {
            add(admin_label(), false, cascade::SHIELD, Entry::Admin);
        }
        if !path.starts_with("shell:") {
            add(crate::pins::pin_label(crate::pins::pin_of(&path).is_some()).0, false, "", Entry::Bar);
        }
        add(if start_pinned(&path) {
            t!("Открепить от меню «Пуск»", "Unpin from Start Menu", ja: "スタート メニューからピン留めを外す", pt: "Desafixar do menu Iniciar", zh: "从“开始”菜单取消固定", tw: "從 [開始] 功能表取消釘選", uk: "Відкріпити від меню «Пуск»")
        } else {
            t!("Закрепить в меню «Пуск»", "Pin to Start Menu", ja: "スタート メニューにピン留めする", pt: "Fixar no menu Iniciar", zh: "固定到“开始”菜单", tw: "釘選到 [開始] 功能表", uk: "Закріпити в меню «Пуск»")
        }, false, "", Entry::Pin);
        if !path.starts_with("shell:") {
            add(t!("Расположение файла", "Open file location", ja: "ファイルの場所を開く", pt: "Abrir local do arquivo", zh: "打开文件所在位置", es: "Abrir ubicación del archivo", de: "Dateipfad öffnen", fr: "Ouvrir l'emplacement du fichier", tr: "Dosya konumunu aç", tw: "開啟檔案位置", uk: "Розташування файлу"), true, "", Entry::Reveal);
        }
    }
    if dir.is_some() {
        if group.is_some() {
            add(opens, true, "", Entry::Folder);
        }
        let (exe, wt) = crate::terminal();
        let face = if wt { r"shell:AppsFolder\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App" } else { exe.as_str() }; // the alias itself has no icon
        add(t!("Открыть в Терминале", "Open in Terminal", ja: "ターミナルで開く", pt: "Abrir no Terminal", zh: "在终端中打开", es: "Abrir en Terminal", de: "In Terminal öffnen", fr: "Ouvrir dans le terminal", tr: "Terminal'de aç", tw: "在終端機中開啟", uk: "Відкрити в Терміналі"), false, face, Entry::Terminal);
    }
    let sheet = dir.clone().or_else(|| Some(path.clone()).filter(|p| std::path::Path::new(p).is_file()));
    if sheet.is_some() {
        add(properties(), true, "", Entry::Properties);
    }
    let mut at = POINT { x, y };
    ClientToScreen(hw, &mut at);
    let (shown, entries): (Vec<_>, Vec<_>) = rows.into_iter().unzip();
    let Some(&entry) = cascade::inner(hw, at, &shown).and_then(|k| entries.get(k)) else { return };
    match entry {
        Entry::Click => {
            // by path: the list may have been read anew while the menu was open
            let list = filtered();
            let row = { let apps = lock_apps(); list.iter().position(|&ai| apps.get(ai).is_some_and(|a| a.path_str == path)) };
            match row {
                Some(i) => return run_act(Act::App(i), zeroed(), 0), // closes Start, or opens the folder in the list
                None => launch_path(&path),
            }
        }
        Entry::Place(j) => return open_place(j),
        Entry::Admin => if let Some(admin) = admin { admin.launch(); return },
        Entry::Folder => if let Some(dir) = &dir { open(&wide(dir)) },
        Entry::Reveal => {
            winrust_common::reveal(&path);
        }
        Entry::Terminal => if let Some(dir) = &dir { crate::terminal_in(dir) },
        Entry::Bar => {
            match crate::pins::pin_of(&path) {
                Some(p) => crate::unpin(p),
                None => crate::pin_exe(&path, ""),
            }
            return crate::refresh_buttons(); // Start stays open
        }
        Entry::Pin => return start_toggle(&path), // here too, its list just changed
        Entry::Properties => if let Some(sheet) = &sheet { crate::show_properties(sheet) },
    }
    close();
}

/// "See more results": a search for what is typed in a folder window, Windows' own or the file manager's that took its place.
pub(crate) unsafe fn more() {
    let q = QUERY.with_borrow(|q| q.trim().to_string());
    close();
    if crate::i18n::file_manager().is_some_and(|exe| crate::i18n::launch::executable_args(&exe, &["--search", &q])) {
        return;
    }
    cascade::open_search(&q);
}

pub(crate) const TIP_TIMER: usize = 61;

thread_local! { static TIP_SINCE: Cell<u64> = const { Cell::new(0) }; } // when the tip of Sign out came up, 0: it is not there

/// The pointer has gone to `over`: the tip of Sign out goes, and comes when the pointer rests there.
pub(in crate::fly) unsafe fn rest_on(hw: HWND, over: Option<Act>) {
    KillTimer(hw, TIP_TIMER);
    if TIP_SINCE.replace(0) != 0 {
        crate::popups::hide_tip(crate::BAR.load(Relaxed) as HWND);
    }
    if over == Some(Act::Power(5)) {
        SetTimer(hw, TIP_TIMER, 450, None);
    }
}

/// The timer of that tip: shows it, and takes it away after 5 s or when the pointer has left.
pub(crate) unsafe fn out_tip(hw: HWND) {
    let there = pointer_target(hw).1 == Some(Act::Power(5));
    let since = TIP_SINCE.get();
    if !there || since != 0 && now_ms() - since > 5000 {
        return rest_on(hw, None);
    }
    if since != 0 {
        return;
    }
    let (_, h) = size(Kind::Start);
    let out = out_rects(h).0;
    let mut at = POINT { x: out.left + 1, y: out.bottom + 1 };
    ClientToScreen(hw, &mut at);
    let s = t!("Закрывает все приложения и завершает сеанс.", "Closes all apps and signs you out.", ja: "すべてのアプリを閉じて、サインアウトします。", pt: "Fecha todos os aplicativos e encerra a sessão.", zh: "关闭所有应用，然后将你注销。", es: "Cierra todas las aplicaciones y tu sesión.", de: "Schließt alle Apps und meldet Sie ab.", fr: "Ferme toutes les applications et vous déconnecte.", tr: "Tüm uygulamaları kapatır ve oturumunuzu kapatır.", tw: "關閉所有應用程式並將您登出。", ko: "모든 앱을 닫고 로그아웃합니다.", uk: "Закриває всі програми та завершує сеанс.");
    if crate::popups::show_tip_at(s.into(), at.x, false, Some(at), true) {
        TIP_SINCE.set(now_ms());
        SetTimer(hw, TIP_TIMER, 200, None);
    }
}

/// The arrow of Sign out: the other ways to leave, as a menu beside it.
pub(crate) unsafe fn power_click(hw: HWND) {
    let (_, h) = size(Kind::Start);
    cascade::run(hw, out_rects(h).1, cascade::Of::Power);
}

// ---------- drawing ----------

unsafe fn lit(dc: HDC, rc: RECT) {
    fill(dc, rc, LIT_EDGE, sc(RAD));
    fill(dc, inset(rc, 1), LIT, sc(RAD - 2));
}

/// The place of one line of text or one symbol, `tall` px high, whose top left corner is `at` from that of `rc`.
fn line(rc: RECT, at: (i32, i32), tall: i32) -> RECT {
    RECT { left: rc.left + sc(at.0), top: rc.top + sc(at.1), right: rc.right, bottom: rc.top + sc(at.1 + tall) }
}

/// Windows' own magnifier, 16 px.
unsafe fn search_icon() -> HICON {
    use windows_sys::Win32::UI::Shell::{SHGSI_ICON, SHGSI_SMALLICON, SHGetStockIconInfo, SHSTOCKICONINFO, SIID_FIND};
    thread_local! { static ICON: Cell<Option<HICON>> = const { Cell::new(None) }; }
    if ICON.get().is_none() {
        let mut info = SHSTOCKICONINFO { cbSize: size_of::<SHSTOCKICONINFO>() as u32, ..zeroed() };
        SHGetStockIconInfo(SIID_FIND, SHGSI_ICON | SHGSI_SMALLICON, &mut info);
        ICON.set(Some(info.hIcon));
    }
    ICON.get().unwrap_or(null_mut())
}

pub(crate) unsafe fn paint(dc: HDC, w: i32, h: i32, [f_txt, f_small, f_glyph, f_arrow, f_title]: [HFONT; 5]) {
    let (over, p) = (OVER.get(), pal());
    let q = QUERY.with_borrow(|q| q.clone());
    let typed = !q.is_empty();
    fill(dc, r(0, 0, w, h), FACE, 0);
    fill(dc, r(0, h - FOOT, w, h), p.bg, 0);
    fill(dc, r(0, h - FOOT, w, h - FOOT + 1), p.line, 0);

    // the list; what filtered() reads is asked for before the app list is locked: it locks that too
    let sy = SCROLL_Y.get();
    if PROGRAMS.get() && !typed {
        KEPT.set(sy);
    }
    let (pins, all) = rows();
    let list = if pins == 0 { filtered() } else { vec![] };
    let folder_icon = wide(&std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())); // a plain folder
    let apps = lock_apps();
    let pinned = lock_pins().items.clone();
    let saved = SaveDC(dc);
    let clip = r(0, top(), w, rows_bottom(h));
    IntersectClipRect(dc, clip.left, clip.top, clip.right, clip.bottom);
    SelectObject(dc, f_small);
    for i in 0..all {
        let rc = row(i, sy);
        if win7::row_clip(rc, h).is_none() {
            continue;
        }
        let chosen = SEL.get() == i && (typed || CHOSEN.get());
        let hot = over == Some(if i < pins { Act::PinItem(i) } else { Act::App(i - pins) });
        let app = list.get(i.wrapping_sub(pins)).and_then(|&ai| apps.get(ai));
        if chosen || hot {
            lit(dc, if typed { rc } else { RECT { top: rc.top + sc(1), bottom: rc.bottom - sc(1), ..rc } });
        }
        let inner = if typed { 0 } else { 16 * app.map_or(0, depth) }; // further in for each folder it is in
        let (name, icon) = match (pinned.get(i).filter(|_| i < pins), app) {
            (Some(crate::start_pins::StartItem::App(path)), _) => (app_name_for_path(&apps, path), wide(path)),
            (Some(crate::start_pins::StartItem::Group { name, .. }), _) => (if name.trim().is_empty() { default_group_name().into() } else { name.clone() }, folder_icon.clone()),
            (None, Some(a)) => (a.name.clone(), if a.is_group { folder_icon.clone() } else { a.path.clone() }),
            _ => continue,
        };
        let x = rc.left + sc(if typed { 4 } else { 3 + inner });
        let ic = cached_icon(&icon, list_icon_px());
        if !ic.is_null() {
            crate::mac::draw_icon(dc, ic, x as f32, ((rc.top + rc.bottom - sc(16)) / 2) as f32, sc(16) as f32, 0.0);
        }
        let at = if typed { (24, 5) } else { (24 + inner, 3) };
        text(dc, &name, line(RECT { right: rc.right - sc(4), ..rc }, at, 16), p.text, DT_LEFT);
    }
    RestoreDC(dc, saved);

    // the scroll strip, when there is something to scroll
    let (view, content) = (win7::rows_avail(h), pitch() * all as i32);
    if content > view && !typed {
        fill(dc, r(STRIP.0, TOP, STRIP.1, h - FOOT - BACK), p.bg, 0);
        let (at, len) = (TOP + 16, view - 32);
        let thumb = (len * view / content).max(24);
        let y = at + (len - thumb) * sy / win7::max_scroll(h, all).max(1);
        fill(dc, r(247, y, 249, y + thumb), i18n::style::rgb(133, 133, 133), 0);
    }

    if typed {
        SelectObject(dc, f_title);
        let title = if all > 0 { t!("Программы", "Programs", ja: "プログラム", pt: "Programas", zh: "程序", tw: "程式") } else { t!("Ничего не найдено", "No items match your search.", ja: "検索条件に一致する項目はありません。", pt: "Nenhum item corresponde à pesquisa.", zh: "没有与搜索条件匹配的项。", tw: "沒有符合搜尋條件的項目。") };
        text(dc, title, r(12, 16, w - 12, 36), if all > 0 { i18n::style::rgb(224, 224, 224) } else { p.dim }, DT_LEFT);
        let rc = more_rect(h);
        if over == Some(Act::More) {
            lit(dc, rc);
        }
        let ic = search_icon();
        if !ic.is_null() {
            crate::mac::draw_icon(dc, ic, (rc.left + sc(4)) as f32, (rc.top + sc(4)) as f32, sc(16) as f32, 0.0);
        }
        SelectObject(dc, f_small);
        text(dc, t!("Показать другие результаты", "See more results", ja: "検索結果の続きを表示", pt: "Ver mais resultados", zh: "查看更多结果", tw: "查看更多結果"), line(rc, (24, 5), 16), p.text, DT_LEFT);
    } else {
        fill(dc, r(16, h - FOOT - BACK, 248, h - FOOT - BACK + 1), p.line, 0);
        let rc = page_rect(h);
        if over == Some(Act::Page) {
            lit(dc, rc);
        }
        let every = PROGRAMS.get();
        SelectObject(dc, f_arrow);
        text(dc, if every { "\u{E76B}" } else { "\u{E76C}" }, line(rc, (7, 4), 13), p.text, DT_LEFT);
        SelectObject(dc, f_small);
        let label = if every { t!("Назад", "Back", ja: "戻る", pt: "Voltar", zh: "后退", tw: "上一頁") } else { t!("Все программы", "All Programs", ja: "すべてのプログラム", pt: "Todos os programas", zh: "所有程序", tw: "所有程式") };
        text(dc, label, line(rc, (40, 3), 16), p.text, DT_LEFT);

        // the places
        for j in 0..place_count(h) {
            let rc = place_rect(j);
            if over == Some(Act::Link(j as u8)) || OPENED.get() == Some(j) {
                lit(dc, rc);
            }
            SelectObject(dc, f_glyph);
            let at = line(rc, (7, 8), 16);
            text(dc, PLACES[j].0, at, p.text, DT_LEFT);
            if j == TERMINAL {
                // a prompt in the empty window
                let (cx, cy) = (at.left + sc(8), at.top + sc(8));
                chevron(dc, cx - sc(3), cy + sc(2), sc(2), 90.0, p.text);
                fill(dc, RECT { left: cx - sc(1), top: cy + sc(4), right: cx + sc(4), bottom: cy + sc(5) }, p.text, 0);
            }
            SelectObject(dc, f_small);
            text(dc, &place_name(j), line(RECT { right: rc.right - sc(20), ..rc }, (32, 9), 16), p.text, DT_LEFT);
            if PLACES[j].2 {
                SelectObject(dc, f_arrow);
                text(dc, "\u{E76C}", line(rc, (151, 10), 13), p.text, DT_LEFT);
            }
        }
        if place_count(h) > SPLIT {
            let y = SIDE_TOP + SIDE_ROW * SPLIT as i32;
            fill(dc, r(269, y, 425, y + 1), p.line, 0);
        }
    }

    // the search box
    let sr = search_rect(h);
    let field = i18n::style::rgb(25, 25, 25);
    fill(dc, sr, i18n::style::rgb(81, 81, 81), sc(RAD));
    fill(dc, inset(sr, 1), field, sc(RAD - 2));
    let quiet = i18n::style::rgb(144, 144, 144);
    if typed {
        let f_cross = CreateFontW(-sc(11), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, wide("Segoe MDL2 Assets").as_ptr());
        SelectObject(dc, f_cross);
        text(dc, "\u{E894}", line(sr, (6, 6), 11), if over == Some(Act::ClearQuery) { p.text } else { quiet }, DT_LEFT);
        SelectObject(dc, f_small);
        DeleteObject(f_cross);
    } else {
        SelectObject(dc, f_glyph);
        text(dc, "\u{E721}", line(sr, (4, 4), 16), quiet, DT_LEFT);
    }
    SelectObject(dc, f_small);
    let box_ = RECT { left: sc(40), right: sr.right - sc(6), ..sr };
    if !ime::paint(dc, &q, box_) {
        let note = NOTE.with_borrow(|n| n.clone()); // "Added to Start": said here, there is no line for it elsewhere
        let hint = t!("Найти программы и файлы", "Search programs and files", ja: "プログラムとファイルの検索", pt: "Pesquisar programas e arquivos", zh: "搜索程序和文件", tw: "搜尋程式及檔案");
        text(dc, if note.is_empty() { hint } else { &note }, line(box_, (7, 4), 16), quiet, DT_LEFT);
    }

    // Sign out, or the power question's two buttons in its place
    if asks_power() {
        let pv = CONFIRM.get().clamp(0, 5) as u8;
        let (cancel, go) = win7::confirm_rects(w, h);
        for (rc, act, label) in [(cancel, Act::PowerNo, crate::power_cancel()), (go, Act::PowerGo(pv), crate::power_verb(pv))] {
            fill(dc, rc, if over == Some(act) { p.active } else { LIT }, sc(RAD));
            text(dc, label, rc, p.text, DT_CENTER);
        }
    } else {
        let (out, arrow) = out_rects(h);
        let (on_out, on_arrow) = (over == Some(Act::Power(5)), over == Some(Act::PowerMenu));
        if on_out || on_arrow {
            let (strong, faint) = (i18n::style::rgb(31, 31, 31), i18n::style::rgb(15, 15, 15));
            fill(dc, RECT { right: arrow.right, ..out }, if on_arrow { strong } else { faint }, sc(RAD));
            fill(dc, out, if on_out { strong } else { faint }, sc(RAD));
        }
        SelectObject(dc, f_glyph);
        text(dc, power_face(5).0, line(out, (6, 4), 16), p.text, DT_LEFT);
        SelectObject(dc, f_small);
        text(dc, crate::power_verb(5), line(out, (27, 4), 16), p.text, DT_LEFT);
        SelectObject(dc, f_arrow);
        text(dc, "\u{E76C}", line(arrow, (4, 5), 13), p.text, DT_LEFT);
    }

    if !typed && pins > 0 {
        paint_open_group(dc, w, h, apps.as_slice(), card(), f_small, f_txt, f_title, icon_px(), None);
    }
    drop(apps);
    if typed {
        disc::hide();
    } else {
        disc::show(match over { Some(Act::Link(j)) => Some(j as usize), _ => OPENED.get() });
    }
}

/// The picture over the panel's top edge: the account's, or the icon of the place under the pointer. A window of its own,
/// since the panel ends below it; the panel owns it, so it goes when the panel goes.
pub(crate) mod disc {
    use super::*;

    const PX: i32 = 64;
    const AT: (i32, i32) = (350, 4); // its center in the panel

    thread_local! {
        static WIN: Cell<HWND> = const { Cell::new(null_mut()) };
        static SHOWN: Cell<Option<Option<usize>>> = const { Cell::new(None) }; // what the picture is of
        static ICONS: RefCell<HashMap<usize, HICON>> = RefCell::new(HashMap::new());
        static FRAME: Cell<(HDC, HBITMAP)> = const { Cell::new((null_mut(), null_mut())) };
        static ALPHA: Cell<u8> = const { Cell::new(255) };
    }

    /// The picture for a panel that was just made, as see-through as the panel is now.
    pub(crate) unsafe fn make(panel: HWND, alpha: u8) {
        SHOWN.set(None);
        ALPHA.set(alpha);
        let class = wide("Static");
        let ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
        WIN.set(CreateWindowExW(ex, class.as_ptr(), null(), WS_POPUP, 0, 0, sc(PX), sc(PX), panel, null_mut(), null_mut(), null()));
        show(None);
    }

    /// No picture while results fill the panel.
    pub(crate) unsafe fn hide() {
        if !WIN.get().is_null() && SHOWN.replace(None).is_some() {
            ShowWindow(WIN.get(), SW_HIDE);
        }
    }

    /// Draws the picture anew when it is of something else than before.
    pub(crate) unsafe fn show(of: Option<usize>) {
        let of = of.filter(|&j| j != 0); // the first place is the user: the account's picture again
        if WIN.get().is_null() || IsWindow(WIN.get()) == 0 || SHOWN.get() == Some(of) {
            return;
        }
        SHOWN.set(Some(of));
        let s = sc(PX);
        let screen = GetDC(null_mut());
        let (odc, obmp) = FRAME.get();
        if !odc.is_null() {
            DeleteDC(odc);
            DeleteObject(obmp);
        }
        let (bmp, _) = crate::mac::dib(screen, s, s);
        let dc = CreateCompatibleDC(screen);
        ReleaseDC(null_mut(), screen);
        SelectObject(dc, bmp);
        FRAME.set((dc, bmp));
        let drawn = of.is_some_and(|j| {
            let ic = ICONS.with_borrow_mut(|m| *m.entry(j).or_insert_with(|| place_icon(j, s)));
            if !ic.is_null() {
                crate::mac::draw_icon(dc, ic, 0.0, 0.0, s as f32, 0.0);
            }
            !ic.is_null()
        });
        if !drawn {
            crate::mac::draw_account(dc, s as f32);
        }
        place();
    }

    unsafe fn place_icon(j: usize, px: i32) -> HICON {
        let path = match j {
            7 => r"shell:AppsFolder\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel".to_string(),
            11 => r"shell:AppsFolder\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App".to_string(),
            12 => "shell:::{2559A1F3-21D7-11D4-BDAF-00C04F60B9F0}".to_string(),
            _ => place_path(j).unwrap_or_default(),
        };
        crate::item_icon(&path, px)
    }

    /// Keeps the picture on its panel while that slides and fades.
    pub(crate) unsafe fn follow(panel: HWND, alpha: u8) {
        if !WIN.get().is_null() && GetWindow(WIN.get(), GW_OWNER) == panel {
            ALPHA.set(alpha);
            place();
        }
    }

    unsafe fn place() {
        let win = WIN.get();
        let panel = if win.is_null() { null_mut() } else { GetWindow(win, GW_OWNER) };
        let (dc, _) = FRAME.get();
        if panel.is_null() || dc.is_null() || SHOWN.get().is_none() {
            return;
        }
        let mut pr: RECT = zeroed();
        GetWindowRect(panel, &mut pr);
        let s = sc(PX);
        let to = POINT { x: pr.left + sc(AT.0) - s / 2, y: pr.top + sc(AT.1) - s / 2 };
        let (size, from) = (SIZE { cx: s, cy: s }, POINT { x: 0, y: 0 });
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: ALPHA.get(), AlphaFormat: AC_SRC_ALPHA as u8 };
        UpdateLayeredWindow(win, null_mut(), &to, &size, dc, &from, 0, &blend, ULW_ALPHA);
        ShowWindow(win, SW_SHOWNOACTIVATE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The numbers of the reference pictures (a 1920x1080 screen at 100 %): the panel is 439x1004 there.
    const H: i32 = 1004;

    fn edges(rc: RECT) -> (i32, i32, i32, i32) {
        (rc.left, rc.top, rc.right, rc.bottom)
    }

    #[test]
    fn the_panel_and_its_rows_are_where_startallback_has_them() {
        SCALE.set(1.0);
        assert_eq!(height(1080 - 40 - 16), H);
        assert_eq!(edges(row(6, 0)), (8, 138, 240, 160));
        assert_eq!(rows_bottom(H), 928);
        assert_eq!(edges(page_rect(H)), (8, 932, 253, 953));
        assert_eq!(edges(search_rect(H)), (12, 968, 249, 992));
        assert_eq!(edges(more_rect(H)), (8, 928, 253, 952));
        assert_eq!(edges(line(row(6, 0), (24, 3), 16)), (32, 141, 240, 157)); // its name, on the reference's px
    }

    #[test]
    fn the_list_stops_where_startallbacks_does() {
        let over = |rows: i32| (rows * ROW - (rows_bottom(H) - TOP)).max(0);
        let last = end(over(57)); // as many programs and folders as in the reference pictures
        assert_eq!([66, 86 + 66, 152 + 66, 284 + 66].map(|sy| whole(sy.min(last))), [86, 152, 218, 350]);
        assert_eq!((last, end(over(56)), end(over(42)), whole(86 - 66)), (350, 328, 0, 0));
    }

    #[test]
    fn the_places_are_where_startallback_has_them() {
        SCALE.set(1.0);
        assert_eq!(edges(place_rect(0)), (263, 52, 431, 85));
        assert_eq!(edges(place_rect(1)), (263, 87, 431, 120));
        assert_eq!(place_rect(SPLIT).top, 265); // three px further down, after the line at 262
        assert_eq!(place_count(H), PLACES.len());
        assert!(place_count(300) < PLACES.len());
        assert!((0..place_count(300)).all(|j| place_rect(j).bottom <= sc(300 - FOOT)));
    }

    #[test]
    fn sign_out_and_its_arrow_share_an_edge() {
        SCALE.set(1.0);
        let (out, arrow) = out_rects(H);
        assert_eq!((edges(out), edges(arrow)), ((261, 968, 337, 992), (337, 968, 358, 992)));
    }

    #[test]
    fn places_with_a_menu_are_the_ones_startallback_gives_an_arrow() {
        let arrows: Vec<usize> = (0..PLACES.len()).filter(|&j| PLACES[j].2).collect();
        assert_eq!(arrows, [0, 1, 2, 3, 4, 5, 6, 7, 9]);
    }
}
