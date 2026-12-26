//! One retained back buffer, one reusable path, and a bounded font cache.
//! Handles are owned exclusively by the thread that created the window.
use crate::scene::{rect, Kind, Point, Props, Rect};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Graphics::{Gdi::*, GdiPlus::*};

fn mix(bg: u32, fg: u32, alpha: f32) -> u32 {
    let a = (alpha * 256.) as u32;
    let b = 256 - a;
    let ch = |mask: u32| (((bg & mask) * b + (fg & mask) * a) >> 8) & mask;
    0xff000000 | ch(0xff00ff) | ch(0xff00)
}
pub struct Paint {
    pub w: i32,
    pub h: i32,
    dc: HDC,
    bitmap: HBITMAP,
    pixels: *mut u32,
    old: HGDIOBJ,
    g: *mut GpGraphics,
    brush: *mut GpSolidFill,
    pen: *mut GpPen,
    path: *mut GpPath,
    family: *mut GpFontFamily,
    fonts: Vec<(i32, bool, *mut GpFont)>,
    mono: *mut GpFont,
    paragraph: *mut GpStringFormat,
    format: *mut GpStringFormat,
    utf16: Vec<u16>,
}
impl Drop for Paint {
    fn drop(&mut self) {
        unsafe {
            for (_, _, font) in self.fonts.drain(..) {
                GdipDeleteFont(font);
            }
            if !self.mono.is_null() {
                GdipDeleteFont(self.mono);
            }
            GdipDeleteFontFamily(self.family);
            GdipDeleteStringFormat(self.format);
            GdipDeleteStringFormat(self.paragraph);
            GdipDeletePath(self.path);
            GdipDeleteBrush(self.brush.cast());
            GdipDeletePen(self.pen);
            GdipDeleteGraphics(self.g);
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}
impl Paint {
    pub unsafe fn new(dst: HDC, w: i32, h: i32) -> Self {
        let dc = CreateCompatibleDC(dst);
        let mut info = BITMAPINFO::default();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let mut data = null_mut();
        let bitmap = CreateDIBSection(dst, &info, DIB_RGB_COLORS, &mut data, null_mut(), 0);
        let bitmap = if bitmap.is_null() {
            CreateCompatibleBitmap(dst, w, h)
        } else {
            bitmap
        };
        let old = SelectObject(dc, bitmap);
        let mut p = Self {
            dc,
            bitmap,
            pixels: data.cast(),
            old,
            w,
            h,
            g: null_mut(),
            pen: null_mut(),
            brush: null_mut(),
            path: null_mut(),
            family: null_mut(),
            fonts: vec![],
            mono: null_mut(),
            format: null_mut(),
            paragraph: null_mut(),
            utf16: Vec::with_capacity(96),
        };
        GdipCreateFromHDC(dc, &mut p.g);
        GdipSetSmoothingMode(p.g, SmoothingModeAntiAlias);
        GdipSetTextRenderingHint(p.g, TextRenderingHintAntiAliasGridFit);
        GdipCreateSolidFill(0xff000000, &mut p.brush);
        GdipCreatePen1(0xff000000, 1., UnitPixel, &mut p.pen);
        GdipCreatePath(FillModeAlternate, &mut p.path);
        GdipCreateFontFamilyFromName(windows_sys::core::w!("Segoe UI"), null_mut(), &mut p.family);
        let mut family = null_mut();
        if GdipCreateFontFamilyFromName(windows_sys::core::w!("Consolas"), null_mut(), &mut family)
            == 0
        {
            GdipCreateFont(family, 13., 0, UnitPixel, &mut p.mono);
            GdipDeleteFontFamily(family);
        }
        GdipStringFormatGetGenericTypographic(&mut p.paragraph);
        GdipSetStringFormatFlags(
            p.paragraph,
            StringFormatFlagsNoWrap | StringFormatFlagsNoClip,
        );
        GdipSetStringFormatLineAlign(p.paragraph, StringAlignmentCenter);
        GdipCreateStringFormat(StringFormatFlagsNoWrap, 0, &mut p.format);
        GdipSetStringFormatLineAlign(p.format, StringAlignmentCenter);
        GdipSetStringFormatTrimming(p.format, StringTrimmingEllipsisCharacter);
        p
    }
    pub unsafe fn present(&self, dst: HDC, r: Rect) {
        BitBlt(
            dst, r.x as i32, r.y as i32, r.w as i32, r.h as i32, self.dc, r.x as i32, r.y as i32,
            SRCCOPY,
        );
    }
    /// Scan-convert a rounded box directly into the retained top-down DIB.
    /// Only called for solid, borderless leaves under a rectangular clip.
    pub fn tile(&mut self, r: Rect, radius: [f32; 4], color: u32, clip: Rect) -> bool {
        if self.pixels.is_null() || r.w < 2. || r.h < 2. || r.w.max(r.h) > 110. {
            return false;
        }
        let left = clip.x.ceil().max(0.) as usize;
        let right = (clip.x + clip.w).floor().min(self.w as f32) as usize;
        let top = r.y.round().max(clip.y.ceil()).max(0.) as usize;
        let bottom = (r.y + r.h)
            .round()
            .min((clip.y + clip.h).floor())
            .min(self.h as f32) as usize;
        if left >= right || top >= bottom {
            return true;
        }
        let rad = radius.map(|a| a.min(r.w.min(r.h) / 2.));
        let color = color | 0xff000000;
        // All native drawing is synchronous and confined to this thread. Finish
        // any queued operations before taking an exclusive view of bitmap storage.
        unsafe {
            GdipFlush(self.g, FlushIntentionSync);
            GdiFlush();
        }
        let pixels = unsafe {
            std::slice::from_raw_parts_mut(self.pixels, self.w as usize * self.h as usize)
        };
        for y in top..bottom {
            let v = y as f32 + 0.5 - r.y;
            let (a, b, d) = if v < r.h / 2. {
                (rad[0], rad[1], v)
            } else {
                (rad[3], rad[2], r.h - v)
            };
            let inset = |k: f32| {
                if d >= k {
                    0.
                } else {
                    k - (d * (2. * k - d)).max(0.).sqrt()
                }
            };
            let l = (r.x + inset(a)).max(left as f32);
            let h = (r.x + r.w - inset(b)).min(right as f32);
            if h - l < 1. {
                continue;
            }
            let row = &mut pixels[y * self.w as usize..(y + 1) * self.w as usize];
            let x = l.ceil() as usize;
            let end = h.floor() as usize;
            row[x..end].fill(color);
            if x > left && l.fract() != 0. {
                row[x - 1] = mix(row[x - 1], color, 1. - l.fract())
            }
            if end < right && h.fract() != 0. {
                row[end] = mix(row[end], color, h.fract())
            }
        }
        true
    }
    pub fn clip(&self, r: Rect) {
        unsafe {
            GdipSetClipRect(self.g, r.x, r.y, r.w, r.h, CombineModeReplace);
        }
    }
    pub fn push_clip(&self) -> u32 {
        unsafe {
            let mut state = 0;
            GdipSaveGraphics(self.g, &mut state);
            GdipSetClipPath(self.g, self.path, CombineModeIntersect);
            state
        }
    }
    pub fn pop(&self, state: u32) {
        unsafe {
            GdipRestoreGraphics(self.g, state);
        }
    }
    pub fn fill(&self, r: Rect, c: u32) {
        unsafe {
            GdipSetSolidFillColor(self.brush, c | 0xff000000);
            GdipFillRectangle(self.g, self.brush.cast(), r.x, r.y, r.w, r.h);
        }
    }
    pub fn stroke(&self, r: Rect, c: u32) {
        unsafe {
            GdipSetPenColor(self.pen, c | 0xff000000);
            GdipDrawRectangle(self.g, self.pen, r.x + 0.5, r.y + 0.5, r.w - 1., r.h - 1.);
        }
    }
    pub fn ink(&self, p: &Props, r: Rect, s: f32) {
        let width = p.font * s;
        let color = p.ink;
        unsafe {
            GdipResetPath(self.path);
            for segment in p.segments() {
                let [a, b, c, d] = crate::curves::mapped(segment, r);
                GdipAddPathBezier(self.path, a.0, a.1, b.0, b.1, c.0, c.1, d.0, d.1);
            }
            if let Some(c) = p.fill {
                GdipClosePathFigure(self.path);
                self.path_fill(c)
            }
            GdipSetPenColor(self.pen, 0xff000000 | color);
            GdipSetPenWidth(self.pen, width);
            GdipSetPenLineJoin(self.pen, LineJoinRound);
            GdipSetPenStartCap(self.pen, LineCapRound);
            GdipSetPenEndCap(self.pen, LineCapRound);
            GdipDrawPath(self.g, self.pen, self.path);
            GdipSetPenWidth(self.pen, 1.);
            GdipSetPenStartCap(self.pen, LineCapFlat);
            GdipSetPenEndCap(self.pen, LineCapFlat);
            GdipSetPenLineJoin(self.pen, LineJoinMiter);
        }
    }
    pub fn line(&self, a: Point, b: Point, c: u32) {
        unsafe {
            GdipSetPenColor(self.pen, c | 0xff000000);
            GdipDrawLine(self.g, self.pen, a.0, a.1, b.0, b.1);
        }
    }
    pub fn circle(&self, (x, y): Point, r: f32, c: u32) {
        unsafe {
            GdipSetSolidFillColor(self.brush, c | 0xff000000);
            GdipFillEllipse(self.g, self.brush.cast(), x - r, y - r, 2. * r, 2. * r);
        }
    }
    pub fn round(&self, r: Rect, radius: f32, c: u32) {
        self.outline(r, [radius; 4], false, &[]);
        self.path_fill(c)
    }
    fn path_fill(&self, c: u32) {
        unsafe {
            GdipSetSolidFillColor(self.brush, c | 0xff000000);
            GdipFillPath(self.g, self.brush.cast(), self.path);
        }
    }
    fn outline(&self, r: Rect, radii: [f32; 4], ellipse: bool, poly: &[Point]) {
        unsafe {
            GdipResetPath(self.path);
            if !poly.is_empty() {
                let to_point = |(u, v): Point| (r.x + u * r.w, r.y + v * r.h);
                let mut a = to_point(*poly.last().unwrap());
                for &p in poly {
                    let b = to_point(p);
                    GdipAddPathLine(self.path, a.0, a.1, b.0, b.1);
                    a = b
                }
            } else if ellipse {
                GdipAddPathEllipse(self.path, r.x, r.y, r.w, r.h);
            } else {
                for (i, radius) in radii.iter().enumerate() {
                    let d = (2. * radius).min(r.w.min(r.h));
                    let (mut x, mut y) = r.edge(i * 2);
                    if d < 0.1 {
                        GdipAddPathLine(self.path, x, y, x, y);
                        continue;
                    }
                    if i == 1 || i == 2 {
                        x -= d
                    }
                    if i >= 2 {
                        y -= d
                    }
                    GdipAddPathArc(self.path, x, y, d, d, 180. + i as f32 * 90., 90.);
                }
            }
            GdipClosePathFigure(self.path);
        }
    }
    pub fn shape(&mut self, p: &Props, r: Rect, s: f32) {
        self.outline(
            r,
            p.corners.map(|x| x * s),
            p.kind == Kind::Ellipse,
            &p.polygon,
        );
        if let Some(c) = p.fill {
            self.path_fill(c)
        }
        if p.border {
            unsafe {
                GdipSetPenColor(self.pen, 0xffcedbd5);
                GdipDrawPath(self.g, self.pen, self.path);
            }
        }
    }
    pub fn code(&mut self, r: Rect, t: &str, c: u32) {
        if self.mono.is_null() {
            self.text(r, t, 12., c, false, false);
            return;
        }
        self.utf16.clear();
        self.utf16.extend(t.encode_utf16());
        let layout = RectF {
            X: r.x,
            Y: r.y,
            Width: r.w,
            Height: r.h,
        };
        unsafe {
            GdipSetStringFormatAlign(self.format, StringAlignmentNear);
            GdipSetSolidFillColor(self.brush, c | 0xff000000);
            GdipDrawString(
                self.g,
                self.utf16.as_ptr(),
                self.utf16.len() as _,
                self.mono,
                &layout,
                self.format,
                self.brush.cast(),
            );
        }
    }
    pub fn paragraph(&mut self, r: Rect, n: &crate::scene::Node, s: f32, dirty: Rect) {
        let para = n.p.paragraph.unwrap();
        let h = para.leading * s;
        let state = self.push_clip();
        std::mem::swap(&mut self.format, &mut self.paragraph);
        unsafe {
            GdipSetTextRenderingHint(self.g, TextRenderingHintAntiAlias);
        }
        for (i, line) in n.lines.rows.iter().enumerate() {
            let row = rect(r.x, r.y + i as f32 * h, r.w, h);
            if row.touches(dirty) {
                self.draw_string(
                    row,
                    line,
                    n.p.font * s,
                    n.p.ink,
                    n.p.strong,
                    para.align as i32,
                )
            }
        }
        std::mem::swap(&mut self.format, &mut self.paragraph);
        self.pop(state);
    }
    pub fn text(&mut self, r: Rect, t: &str, size: f32, c: u32, bold: bool, center: bool) {
        self.draw_string(r, t, size, c, bold, i32::from(center))
    }
    fn draw_string(&mut self, r: Rect, t: &str, size: f32, c: u32, bold: bool, align: i32) {
        if t.is_empty() || r.w < 1. || r.h < 1. {
            return;
        }
        unsafe {
            let key = (size * 4.).round().clamp(4., 2400.) as i32;
            let font = if let Some(f) = self.fonts.iter().find(|f| f.0 == key && f.1 == bold) {
                f.2
            } else {
                let mut f = null_mut();
                GdipCreateFont(
                    self.family,
                    key as f32 / 4.,
                    if bold { 1 } else { 0 },
                    UnitPixel,
                    &mut f,
                );
                if self.fonts.len() >= 96 {
                    GdipDeleteFont(self.fonts.remove(0).2);
                }
                self.fonts.push((key, bold, f));
                f
            };
            self.utf16.clear();
            self.utf16.extend(t.encode_utf16());
            let layout = RectF {
                X: r.x,
                Y: r.y,
                Width: r.w,
                Height: r.h,
            };
            GdipSetStringFormatAlign(self.format, align);
            GdipSetSolidFillColor(self.brush, c | 0xff000000);
            GdipDrawString(
                self.g,
                self.utf16.as_ptr(),
                self.utf16.len() as i32,
                font,
                &layout,
                self.format,
                self.brush.cast(),
            );
        }
    }
    pub fn label(&mut self, x: f32, y: f32, w: f32, t: &str, c: u32, bold: bool) {
        self.text(
            rect(x, y, w, 26.),
            t.lines().next().unwrap_or_default(),
            13.,
            c,
            bold,
            false,
        )
    }
    pub fn snapshot(&self, file: &std::path::Path) -> bool {
        unsafe {
            let mut img = null_mut();
            GdipCreateBitmapFromHBITMAP(self.bitmap, null_mut(), &mut img);
            let name: Vec<_> = file.to_string_lossy().encode_utf16().chain([0]).collect();
            let png = windows_sys::core::GUID::from_u128(0x557cf406_1a04_11d3_9a73_0000f81ef32e);
            let result = GdipSaveImageToFile(img.cast(), name.as_ptr(), &png, null());
            GdipDisposeImage(img.cast());
            result == 0
        }
    }
}
