//! topbar: text as Explorer's taskbar has it, and StartAllBack's Start and menus with it: ClearType's letter shapes and widths
//! in plain gray, without color fringes. Only DrawThemeTextEx draws that, and only into a DIB section, so the place a text goes
//! to is copied into one and back. Compared with pictures of StartAllBack, every pixel is the same.

use super::*;
use windows_sys::Win32::UI::Controls::{DTT_COMPOSITED, DTT_TEXTCOLOR, DTTOPTS, DrawThemeTextEx, HTHEME, OpenThemeData};

thread_local! {
    static THEME: Cell<HTHEME> = const { Cell::new(0) };
    static PAPER: Cell<(HDC, HBITMAP, i32, i32)> = const { Cell::new((null_mut(), null_mut(), 0, 0)) }; // grows to the largest text
}

/// The StartAllBack look has its texts this way.
pub(crate) fn on() -> bool {
    style() == Style::Sab
}

/// A drawing surface of at least `w` x `h` px, kept between calls.
unsafe fn paper(w: i32, h: i32) -> HDC {
    let (dc, bmp, pw, ph) = PAPER.get();
    if w <= pw && h <= ph {
        return dc;
    }
    let (w, h) = (w.max(pw).max(320), h.max(ph).max(32));
    let dc = if dc.is_null() { CreateCompatibleDC(null_mut()) } else { dc };
    let (new, _) = mac::dib(dc, w, h);
    if dc.is_null() || new.is_null() {
        return null_mut();
    }
    SelectObject(dc, new);
    if !bmp.is_null() {
        DeleteObject(bmp);
    }
    PAPER.set((dc, new, w, h));
    dc
}

/// `r` with the px `over` the text of a single line is too long for it: on the side its alignment leaves free.
fn widened(r: RECT, over: i32, flags: u32) -> RECT {
    let left = if flags & DT_RIGHT != 0 { over } else if flags & DT_CENTER != 0 { over / 2 } else { 0 };
    RECT { left: r.left - left, right: r.right + over - left, ..r }
}

/// Draws `s` into `r` with the font `dc` has, `flags` as for DrawTextW. false: it could not, and nothing was drawn.
pub(crate) unsafe fn draw(dc: HDC, s: &str, r: RECT, color: u32, flags: u32) -> bool {
    let t: Vec<u16> = s.encode_utf16().collect();
    if t.is_empty() || r.right <= r.left || r.bottom <= r.top {
        return true;
    }
    // some places are measured with DirectWrite, whose lines come out a px or two shorter: that is no reason for "..."
    let over = if flags & DT_SINGLELINE != 0 { measure(dc, s, 0, DT_SINGLELINE | DT_NOPREFIX).0 - (r.right - r.left) } else { 0 };
    let r = if (1..=sc(3)).contains(&over) { widened(r, over, flags) } else { r };
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    let paper = paper(w, h);
    if THEME.get() == 0 {
        THEME.set(OpenThemeData(null_mut(), wide("CompositedWindow::Window").as_ptr()));
    }
    if paper.is_null() || THEME.get() == 0 {
        return false;
    }
    BitBlt(paper, 0, 0, w, h, dc, r.left, r.top, SRCCOPY);
    let was = SelectObject(paper, GetCurrentObject(dc, OBJ_FONT as u32));
    let look = DTTOPTS { dwSize: size_of::<DTTOPTS>() as u32, dwFlags: DTT_COMPOSITED | DTT_TEXTCOLOR, crText: color, ..zeroed() };
    let mut at = RECT { left: 0, top: 0, right: w, bottom: h };
    let ok = DrawThemeTextEx(THEME.get(), paper, 0, 0, t.as_ptr(), t.len() as i32, flags, &mut at, &look) >= 0;
    SelectObject(paper, was); // the font is the caller's to delete
    if ok {
        BitBlt(dc, r.left, r.top, w, h, paper, 0, 0, SRCCOPY);
    } else {
        THEME.set(0); // the theme was changed since: the next text opens it anew
    }
    ok
}

/// Width and height of `s` as `draw` lays it out: on one line, or in lines of at most `max_w` px with DT_WORDBREAK.
pub(crate) unsafe fn measure(dc: HDC, s: &str, max_w: i32, flags: u32) -> (i32, i32) {
    let t: Vec<u16> = s.encode_utf16().collect();
    let mut r = RECT { left: 0, top: 0, right: max_w, bottom: 0 };
    if !t.is_empty() {
        DrawTextW(dc, t.as_ptr(), t.len() as i32, &mut r, flags | DT_CALCRECT);
    }
    (r.right, r.bottom)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_a_little_too_long_gets_the_missing_px() {
        let r = RECT { left: 100, top: 0, right: 150, bottom: 16 };
        let x = |flags| { let r = widened(r, 3, flags); (r.left, r.right) };
        assert_eq!((x(DT_LEFT), x(DT_CENTER), x(DT_RIGHT)), ((100, 153), (99, 152), (97, 150)));
    }

    #[test]
    fn the_letters_are_gray_and_as_wide_as_cleartype_has_them() {
        unsafe {
            let (w, h) = (90, 20);
            let dc = CreateCompatibleDC(null_mut());
            let (bmp, bits) = mac::dib(dc, w, h);
            SelectObject(dc, bmp);
            let font = CreateFontW(-12, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, wide("Segoe UI").as_ptr());
            SelectObject(dc, font);
            std::slice::from_raw_parts_mut(bits, (w * h) as usize).fill(0x0006_0606);
            if !draw(dc, "Documents", RECT { left: 4, top: 2, right: w, bottom: 18 }, 0x00FF_FFFF, DT_SINGLELINE | DT_NOPREFIX) {
                return; // a session without themes: DirectWrite draws it then
            }
            GdiFlush();
            let px = std::slice::from_raw_parts(bits, (w * h) as usize);
            assert!(px.iter().any(|p| p & 255 > 200));
            assert!(px.iter().all(|p| p & 255 == p >> 8 & 255 && p & 255 == p >> 16 & 255));
            DeleteObject(font);
            DeleteDC(dc);
            DeleteObject(bmp);
        }
    }
}
