//! topbar: the StartAllBack look (`startallback` in style.txt), for people who come from that setup: a flat black bar 40 px
//! high, 58 px buttons with 32 px icons, a 2 px line under a running app and 32 px cells for all that is right of them.
//! The numbers were read off StartAllBack 3.9 on Windows Server 2025 at 100 % (lab\reference.ps1 pictures it).

use super::*;
use windows_sys::Win32::Graphics::GdiPlus::{GdipCreateLineBrush, GdipFillPolygon, GpLineGradient, PointF, WrapModeTileFlipXY};

/// The look is on, and the bar lies along the top or bottom edge (a side bar keeps the common layout).
pub(crate) fn on() -> bool {
    style() == Style::Sab && !vert()
}

pub(crate) const BAR: i32 = 40; // the bar's height
pub(crate) const ICON: i32 = 32; // an app's icon
pub(crate) const AIR: i32 = 13; // on both sides of it: 58 px a button
pub(crate) const START: i32 = 56; // the Start button
pub(crate) const APPS: i32 = 58; // where the first app button begins
pub(crate) const CELL: i32 = 32; // a tray icon, the language, the network, the volume, quick settings, the bell
pub(crate) const DESK: i32 = 7; // the show-desktop strip in the corner
const RAD: i32 = 8; // a highlight's corner, as a diameter
const STACK: i32 = 5; // what a group's button gives up at its right for the edge of a second one: a gap of 1 px, then 4 px
const LINE: u32 = rgb(171, 170, 166); // under a running app
const ALERT: u32 = rgb(127, 57, 0); // a button whose window asks for attention
const ALERT_LINE: u32 = rgb(255, 114, 0);

/// A highlight: its outermost px are darker than the rest, which is what makes its corners look round.
unsafe fn face(dc: HDC, r: RECT, c: u32) {
    let p = pal();
    fill(dc, r, mix(p.bg, c, 0.75), sc(RAD));
    fill(dc, RECT { left: r.left + 1, top: r.top + 1, right: r.right - 1, bottom: r.bottom - 1 }, c, sc(RAD - 2));
}

/// The line under a running app inside its button (`x`, `bw` wide) on a bar `h` high.
fn line_rect(x: i32, bw: i32, h: i32) -> RECT {
    RECT { left: x + sc(6), top: h - sc(2), right: x + bw - sc(6), bottom: h }
}

/// The four panes of the logo in a box of 25 units: left ones lower, right ones reaching the box's edges.
const PANES: [[(f32, f32); 4]; 4] = [
    [(0.0, 3.32), (10.5, 1.95), (10.5, 11.74), (0.0, 11.74)],
    [(11.88, 1.73), (25.0, 0.02), (25.0, 11.74), (11.88, 11.74)],
    [(0.0, 13.12), (10.5, 13.12), (10.5, 23.09), (0.0, 21.75)],
    [(11.88, 13.12), (25.0, 13.12), (25.0, 25.0), (11.88, 23.31)],
];

/// `plain`: in one colour, as it is while the pointer is on it or Start is open. Its own blue deepens from corner to corner.
unsafe fn logo(dc: HDC, r: RECT, plain: Option<u32>) {
    let mut g: *mut GpGraphics = null_mut();
    if GdipCreateFromHDC(dc, &mut g) != 0 || g.is_null() {
        return;
    }
    GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
    GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
    let k = display_scale();
    let (x, y) = (r.left as f32 + 15.0 * k, r.top as f32 + (((r.bottom - r.top) as f32 - 25.0 * k) / 2.0).floor());
    let argb = |c: u32| 0xFF00_0000 | (c & 255) << 16 | (c & 0xFF00) | (c >> 16 & 255);
    let (from, to) = plain.map_or((rgb(0, 120, 207), rgb(0, 98, 225)), |c| (c, c));
    let mut br: *mut GpLineGradient = null_mut();
    GdipCreateLineBrush(&PointF { X: x, Y: y }, &PointF { X: x + 25.0 * k, Y: y + 25.0 * k }, argb(from), argb(to), WrapModeTileFlipXY, &mut br);
    for pane in PANES {
        let pts = pane.map(|(px, py)| PointF { X: x + px * k, Y: y + py * k });
        GdipFillPolygon(g, br as *mut GpBrush, pts.as_ptr(), pts.len() as i32, FillModeAlternate);
    }
    GdipDeleteBrush(br as *mut GpBrush);
    GdipDeleteGraphics(g);
}

/// The font of the arrow that shows the hidden tray icons: smaller than the other symbols.
unsafe fn arrow_font() -> HFONT {
    thread_local! { static FONT: Cell<(i32, HFONT)> = const { Cell::new((0, null_mut())) }; }
    let (px, was) = (sc(12), FONT.get());
    if was.0 != px {
        if !was.1.is_null() {
            DeleteObject(was.1);
        }
        FONT.set((px, CreateFontW(-px, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, wide(winrust_common::style::icon_face()).as_ptr())));
    }
    FONT.get().1
}

pub(super) unsafe fn paint(dc: HDC, cr: RECT, [f_txt, f_small, f_glyph, _]: [HFONT; 4]) {
    let (l, h, p) = (layout(cr.right), cr.bottom, pal());
    let mid = h / 2;
    let cell = |x: i32, w: i32| RECT { left: x, top: 0, right: x + w, bottom: h };
    let dragging = BUTTON_DRAG.with_borrow(|d| d.as_ref().filter(|d| d.moved).map(|d| (d.button.clone(), d.cur_x - d.grab)));
    let hot = if dragging.is_some() { -1 } else { HOT.get() };
    let lit = |key: i32, on: bool, r: RECT| unsafe {
        let t = hv(key, on);
        if t > 0.01 {
            face(dc, r, mix(p.bg, p.hover, t));
        }
    };
    let fg = GetForegroundWindow();

    SelectObject(dc, f_txt);
    BTNS.with_borrow(|btns| {
        let n = btns.len().min(PRIMARY_N.get());
        let keys: Vec<Option<DragButton>> = (0..n).map(|i| if i == 0 { None } else { key_for_button(&btns[i]) }).collect();
        let mut order: Vec<usize> = (0..n).collect();
        if let Some((d, _)) = &dragging {
            if let Some(at) = keys.iter().position(|k| k.as_ref() == Some(d)) {
                order.remove(at);
                order.push(at); // the dragged button lies over the others
            }
        }
        for i in order {
            let b = &btns[i];
            if i == 0 {
                let r = cell(l.start_x, sc(START));
                let open = fly::is_open(fly::Kind::Start);
                if open {
                    face(dc, r, p.active);
                } else {
                    lit(0, hot == 0, r);
                }
                logo(dc, r, if open { Some(rgb(166, 165, 161)) } else { (hot == 0).then_some(rgb(223, 222, 220)) });
                continue;
            }
            let lifted = dragging.as_ref().is_some_and(|(d, _)| keys[i].as_ref() == Some(d));
            let x = if lifted {
                let x = dragging.as_ref().map_or(0, |d| d.1).clamp(l.x0, (l.apps.0 - l.bw).max(l.x0));
                SLIDE.with_borrow_mut(|v| if let Some(e) = v.iter_mut().find(|(k, _)| Some(k) == keys[i].as_ref()) { e.1 = x as f32 });
                x
            } else {
                slide_x(&keys[i], l.btn_pos(i as i32))
            };
            let bw = l.btn_width(i as i32);
            let act = b.wins.contains(&fg);
            let att = !act && flash_phase() && flashing_in(&b.wins);
            let (th, ta) = (if lifted { 1.0 } else { hv(i as i32, hot == i as i32) }, hv(2000 + i as i32, act));
            // the pointer lifts the window in front a little further
            let c = if att { ALERT } else { mix(mix(p.bg, p.hover, th), mix(p.active, p.text, 0.1 * th), ta) };
            let labeled = show_labels() && !b.wins.is_empty() && bw > l.bw + sc(16);
            if c != p.bg {
                let stack = if b.wins.len() > 1 && !labeled { sc(STACK) } else { 0 };
                face(dc, cell(x, bw - stack), c);
                if stack > 0 {
                    fill(dc, cell(x + bw - stack + 1, stack - 1), mix(p.bg, c, 0.88), sc(4));
                }
            }
            let ic = match b.pin {
                Some(k) => PINS.with_borrow(|pins| pins.get(k).map_or(null_mut(), |k| k.icon)),
                None => b.icon,
            };
            let ic = if ic.is_null() { b.wins.first().map_or(ic, |&w| icon_of(w)) } else { ic };
            let isz = icon_px().min(bw - sc(6)).min(h - sc(8));
            let ix = if labeled { x + sc(AIR) } else { x + (bw - isz) / 2 };
            task_icon(dc, ic, ix, (h - isz) / 2, isz, false, &b.wins); // the button's own colour is the alert
            if labeled {
                SelectObject(dc, f_small);
                text(dc, &b.title, RECT { left: ix + isz + sc(8), top: 0, right: x + bw - sc(8), bottom: h }, p.text, DT_LEFT);
            }
            if !b.wins.is_empty() {
                fill(dc, line_rect(x, bw, h), if att { ALERT_LINE } else { mark_color(&b.wins).unwrap_or(LINE) }, sc(2));
            }
        }
        SLIDE.with_borrow_mut(|v| v.retain(|(k, _)| keys.iter().any(|x| x.as_ref() == Some(k))));
    });

    // the tray
    let has_chevron = tray::chevron_shown();
    if has_chevron {
        let r = cell(l.apps.0, sc(CELL));
        lit(TAPP, hot == TAPP, r);
        let open = IsWindowVisible(TRAYFLY.get()) != 0;
        SelectObject(dc, arrow_font());
        text(dc, if open == at_top() { "\u{E70E}" } else { "\u{E70D}" }, r, p.text, DT_CENTER);
    }
    let bar = bar_idx();
    TAPPS.with_borrow(|t| {
        for (k, &ix) in bar.iter().enumerate() {
            let (id, ti) = ((k + 1) as i32, &t[ix]);
            let x = l.apps.0 + tray::tray_slot(k, has_chevron) as i32 * sc(CELL);
            lit(TAPP + id, hot == TAPP + id, cell(x, sc(CELL)));
            if !ti.icon.is_null() {
                let r = tray::main_icon_bounds(cr, x);
                icon_contrast::draw(dc, r.left, r.top, ti.icon, r.right - r.left);
                tray_attention(dc, ix, r.left, r.top, r.right - r.left);
            }
        }
    });
    widgets::paint(dc, l.wid.0, 0, h);
    argus::place_tray(l.sys.0, l.sys.1, 0, h);
    paint_power(dc, &l, hot, f_glyph, &cell);

    // the volume, the network, the language and quick settings, a cell each
    for (id, x, w) in cells(&l) {
        let r = cell(x, w);
        lit(id, hot == id || id == BAT_I && fly::is_open(fly::Kind::Quick), r);
        SelectObject(dc, f_glyph);
        match id {
            VOL_I => {
                let (vol, muted) = VOL.get();
                text(dc, if muted || vol == 0 { "\u{E74F}" } else if vol < 34 { "\u{E993}" } else if vol < 67 { "\u{E994}" } else { "\u{E995}" }, r, p.text, DT_CENTER);
            }
            WIFI_I => net_icon(dc, (r.left + r.right) / 2, mid, sc(16), f_glyph),
            LANG => {
                SelectObject(dc, f_small);
                paint_language(dc, r, p.text);
            }
            _ => text(dc, "\u{F4C3}", r, p.text, DT_CENTER),
        }
    }

    // the time over the date, both plain
    let cb = cell(l.clock.0, l.clock.1 - l.clock.0);
    lit(CLOCK, hot == CLOCK || fly::is_open(fly::Kind::Cal) && !fly::month_only(), cb);
    let (tm, dt) = clock_texts();
    SelectObject(dc, f_small);
    text(dc, &tm, RECT { top: sc(4), bottom: sc(20), ..cb }, p.text, DT_CENTER);
    text(dc, &dt, RECT { top: sc(21), bottom: sc(37), ..cb }, p.text, DT_CENTER);

    let br = cell(l.clock.1, sc(CELL));
    lit(BELL, hot == BELL, br);
    let waiting = notif::LIST.lock().is_ok_and(|n| n.as_ref().is_some_and(|n| !n.is_empty()));
    SelectObject(dc, f_glyph);
    text(dc, if waiting { "\u{F2A5}" } else { "\u{F2A3}" }, br, if waiting { rgb(168, 165, 162) } else { p.text }, DT_CENTER);
    let t = hv(SHOWDESK, hot == SHOWDESK);
    if t > 0.01 {
        fill(dc, cell(cr.right - sc(DESK), sc(DESK)), mix(p.bg, p.active, t), 0);
    }
}

/// The cells between the tray and the clock: the volume, the network, the language, quick settings.
fn cells(l: &Layout) -> Vec<(i32, i32, i32)> {
    let mut x = l.sys.0;
    let mut v = vec![];
    for (id, w) in [(VOL_I, CELL), (WIFI_I, CELL), (LANG, lang_slot()), (BAT_I, CELL)] {
        if w > 0 {
            v.push((id, x, sc(w)));
            x += sc(w);
        }
    }
    v
}

/// Where the tip of one of those points at.
pub(super) fn tip_x(id: i32, l: &Layout) -> Option<i32> {
    let id = if id == SYS_GRP { BAT_I } else { id };
    cells(l).iter().find(|c| c.0 == id).map(|&(_, x, w)| x + w / 2)
}

/// What lies at `x` right of the app buttons and the tray, by the cells `paint` draws. None: not this look's to say.
pub(super) fn right_hit(x: i32, l: &Layout) -> Option<i32> {
    if x >= l.clock.1 + sc(CELL) {
        return Some(SHOWDESK);
    }
    if x >= l.clock.1 {
        return Some(BELL);
    }
    if x >= l.clock.0 || x < l.sys.0 || x >= l.sys.1 {
        return None;
    }
    cells(l).iter().rfind(|c| x >= c.1).map(|c| c.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_button_and_its_line_match_startallback() {
        SCALE.set(1.0);
        assert_eq!(fit::compact_width(ICON, AIR), 58);
        let r = line_rect(APPS + 58, 58, BAR); // the second button of the reference picture: the line spans 122..168
        assert_eq!((r.left, r.right, r.top, r.bottom), (122, 168, 38, 40));
    }

    #[test]
    fn the_logo_stays_in_its_box() {
        for pane in PANES {
            assert!(pane.iter().all(|&(x, y)| (0.0..=25.0).contains(&x) && (0.0..=25.0).contains(&y)));
        }
    }
}
