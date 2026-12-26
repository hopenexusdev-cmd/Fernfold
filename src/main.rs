#![windows_subsystem = "windows"]
mod curves;
mod formats;
mod layout;
mod paint;
mod scene;
mod studio;
mod styles;
mod typography;
mod verify;

use paint::Paint;
use scene::{rect, Point, Rect};
use std::{
    cell::RefCell,
    path::{Path as File, PathBuf},
    ptr::{null, null_mut},
    time::Instant,
};
use studio::{Action, Field, Studio};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::{
            Gdi::*,
            GdiPlus::{GdiplusShutdown, GdiplusStartup, GdiplusStartupInput},
        },
        System::{
            LibraryLoader::GetModuleHandleW,
            ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
            Threading::GetCurrentProcess,
        },
        UI::{
            Controls::{Dialogs::*, EM_LIMITTEXT, EM_SETSEL},
            Input::KeyboardAndMouse::*,
            WindowsAndMessaging::*,
        },
    },
};
fn wide(t: &str) -> Vec<u16> {
    t.encode_utf16().chain([0]).collect()
}
fn position(v: LPARAM) -> Point {
    (v as i16 as f32, (v >> 16) as i16 as f32)
}
fn down(k: u16) -> bool {
    unsafe { GetKeyState(k as i32) < 0 }
}

unsafe fn dialog(hwnd: HWND, open: bool, ext: &str) -> Option<PathBuf> {
    let html = ext == "html";
    let mut buffer = [0u16; 32768];
    let filter = wide(if open {
        "Design or reference\0*.fern;*.htm;*.html;*.xml\0Fernfold project\0*.fern\0HTML\0*.htm;*.html\0Android hierarchy\0*.xml\0"
    } else if ext == "svg" {
        "SVG asset\0*.svg\0"
    } else if html {
        "HTML page\0*.html\0"
    } else {
        "Fernfold project\0*.fern\0"
    });
    let suffix = wide(ext);
    let mut d = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as _,
        hwndOwner: hwnd,
        lpstrFilter: filter.as_ptr(),
        lpstrFile: buffer.as_mut_ptr(),
        nMaxFile: buffer.len() as _,
        lpstrDefExt: suffix.as_ptr(),
        Flags: OFN_NOCHANGEDIR
            | OFN_PATHMUSTEXIST
            | OFN_EXPLORER
            | if open {
                OFN_FILEMUSTEXIST
            } else {
                OFN_OVERWRITEPROMPT
            },
        ..Default::default()
    };
    let ok = if open {
        GetOpenFileNameW(&mut d)
    } else {
        GetSaveFileNameW(&mut d)
    };
    if ok == 0 {
        return None;
    }
    use std::os::windows::ffi::OsStringExt;
    let path = PathBuf::from(std::ffi::OsString::from_wide(
        &buffer[..buffer.iter().position(|c| *c == 0)?],
    ));
    if !open
        && !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(ext))
    {
        MessageBoxW(
            hwnd,
            w!("Choose the extension shown in the Save dialog."),
            w!("Fernfold"),
            MB_ICONWARNING,
        );
        return None;
    }
    Some(path)
}
fn rgb(c: u32) -> u32 {
    ((c >> 16) & 255) | (c & 0xff00) | ((c & 255) << 16)
}
// Ownership of the UTF-16 allocation transfers to Windows on success only.
unsafe fn copy_code(hwnd: HWND, s: &str) -> bool {
    use windows_sys::Win32::{
        Foundation::GlobalFree,
        System::{DataExchange::*, Memory::*},
    };
    let data = wide(s);
    let block = GlobalAlloc(GMEM_MOVEABLE, data.len() * 2);
    if block.is_null() {
        return false;
    }
    let dst = GlobalLock(block).cast::<u16>();
    if dst.is_null() {
        GlobalFree(block);
        return false;
    }
    std::ptr::copy_nonoverlapping(data.as_ptr(), dst, data.len());
    GlobalUnlock(block);
    if OpenClipboard(hwnd) == 0 {
        GlobalFree(block);
        return false;
    }
    let ok = EmptyClipboard() != 0 && !SetClipboardData(13, block).is_null();
    CloseClipboard();
    if !ok {
        GlobalFree(block);
    }
    ok
}
struct Window {
    ui: Studio,
    surface: Option<Paint>,
    recovery: PathBuf,
    target: Option<PathBuf>,
    last_recovery: u64,
    saved: u64,
    field: Option<(HWND, Field)>,
    colors: [u32; 16],
    full: bool,
    dirty: Option<Rect>,
}
impl Window {
    fn new(root: scene::Node, recovery: PathBuf) -> Self {
        Self {
            ui: Studio::new(root),
            surface: None,
            recovery,
            target: None,
            last_recovery: 0,
            saved: 0,
            field: None,
            colors: [0xffffff; 16],
            full: true,
            dirty: None,
        }
    }
    unsafe fn repaint(&mut self, hwnd: HWND) {
        self.full = true;
        InvalidateRect(hwnd, null(), 0);
    }
    unsafe fn damage(&mut self, hwnd: HWND, r: Rect) {
        let a = self.ui.area;
        let dirty = RECT {
            left: r.x.floor().max(a.x) as i32,
            top: r.y.floor().max(a.y) as i32,
            right: (r.x + r.w).ceil().min(a.x + a.w) as i32,
            bottom: (r.y + r.h).ceil().min(a.y + a.h) as i32,
        };
        if dirty.left < dirty.right && dirty.top < dirty.bottom {
            let bounds = rect(
                dirty.left as f32,
                dirty.top as f32,
                (dirty.right - dirty.left) as f32,
                (dirty.bottom - dirty.top) as f32,
            );
            self.dirty = Some(self.dirty.map_or(bounds, |old| old.union(bounds)));
            InvalidateRect(hwnd, &dirty, 0);
            if self.ui.code && !self.ui.preview && self.ui.dragging() {
                let q = self.ui.code_rect();
                let code = RECT {
                    left: q.x as _,
                    top: (q.y + 37.) as _,
                    right: (q.x + q.w) as _,
                    bottom: (q.y + q.h) as _,
                };
                InvalidateRect(hwnd, &code, 0);
            }
        }
    }
    unsafe fn paint(&mut self, h: HWND) {
        let mut ps = PAINTSTRUCT::default();
        let dst = BeginPaint(h, &mut ps);
        let (w, hgt) = (self.ui.w as i32, self.ui.h as i32);
        if w > 0 && hgt > 0 && !dst.is_null() {
            if self.surface.as_ref().is_none_or(|p| p.w != w || p.h != hgt) {
                self.surface = Some(Paint::new(dst, w, hgt));
                self.full = true
            }
            let p = self.surface.as_mut().unwrap();
            let q = ps.rcPaint;
            let r = rect(
                q.left as f32,
                q.top as f32,
                (q.right - q.left) as f32,
                (q.bottom - q.top) as f32,
            );
            let mut damage = self.dirty.take();
            if self.full {
                damage = None
            }
            self.ui.draw(p, damage);
            if damage.is_some() && self.ui.dragging() && self.ui.code {
                self.ui.draw_code(p, false)
            }
            self.full = false;
            p.present(dst, r)
        }
        EndPaint(h, &ps);
    }
    unsafe fn start_field(&mut self, h: HWND, field: Field, r: Rect) {
        if self.ui.scene.current().p.locked && field != Field::ViewWidth {
            return;
        }
        let multiline =
            field == Field::Label && self.ui.scene.current().p.kind == scene::Kind::Text;
        let text = wide(&self.ui.field(field).replace('\n', "\r\n"));
        let height = if multiline { 108 } else { 30 };
        let flags = if multiline {
            WS_VSCROLL | (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32
        } else {
            ES_AUTOHSCROLL as u32
        };
        let e = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            w!("EDIT"),
            text.as_ptr(),
            WS_CHILD | WS_VISIBLE | flags,
            r.x as i32,
            (r.y as i32).min(self.ui.h as i32 - height).max(0),
            (r.w as i32).max(40),
            height,
            h,
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if e.is_null() {
            return;
        }
        SendMessageW(e, WM_SETFONT, GetStockObject(DEFAULT_GUI_FONT) as _, 1);
        SendMessageW(e, EM_LIMITTEXT, 12000, 0);
        SetFocus(e);
        SendMessageW(e, EM_SETSEL, 0, -1);
        self.field = Some((e, field))
    }
    unsafe fn end_field(&mut self, h: HWND, commit: bool) {
        if let Some((e, f)) = self.field.take() {
            if commit {
                let mut text = vec![0; GetWindowTextLengthW(e) as usize + 1];
                let len = GetWindowTextW(e, text.as_mut_ptr(), text.len() as i32);
                self.ui
                    .update(f, String::from_utf16_lossy(&text[..len as usize]));
            }
            DestroyWindow(e);
            SetFocus(h);
            self.repaint(h);
        }
    }
    fn recover(&mut self) -> bool {
        if self.ui.scene.revision == self.last_recovery {
            return true;
        }
        match formats::save(&self.recovery, &self.ui.scene.root) {
            Ok(_) => {
                self.last_recovery = self.ui.scene.revision;
                self.ui.status = "Saved to local recovery".into();
                true
            }
            Err(e) => {
                self.ui.status = format!("Recovery failed: {e}");
                false
            }
        }
    }
    unsafe fn confirm_replace(&mut self, h: HWND) -> bool {
        if self.ui.scene.revision == self.saved {
            return true;
        }
        match MessageBoxW(
            h,
            w!("Save the current project before continuing?"),
            w!("Fernfold"),
            MB_YESNOCANCEL | MB_ICONQUESTION,
        ) {
            IDYES => self.save(h, false),
            IDNO => true,
            _ => false,
        }
    }
    unsafe fn save(&mut self, h: HWND, save_as: bool) -> bool {
        let path =
            if save_as { None } else { self.target.clone() }.or_else(|| dialog(h, false, "fern"));
        if let Some(path) = path {
            match formats::save(&path, &self.ui.scene.root) {
                Ok(_) => {
                    self.ui.title = file_title(&path);
                    self.target = Some(path);
                    self.saved = self.ui.scene.revision;
                    self.ui.status = "Project saved".into();
                    return true;
                }
                Err(e) => self.ui.status = format!("Save failed: {e}"),
            }
        }
        false
    }
    unsafe fn command(&mut self, h: HWND, cmd: Action, r: Rect) {
        use Action::*;
        self.ui.finish(false);
        if self.ui.preview
            && !matches!(
                cmd,
                Preview
                    | Viewport(_)
                    | Edit(Field::ViewWidth)
                    | Save
                    | SaveAs
                    | Open
                    | New
                    | Export
                    | Fit
                    | Actual
                    | Zoom(_)
                    | Tool(_)
                    | CopyCode
                    | Browser
                    | CheckPage
            )
        {
            return;
        }
        match cmd {
            Edit(f) => self.start_field(h, f, r),
            Save | SaveAs => {
                self.save(h, cmd == SaveAs);
            }
            SaveCode => {
                let s = self.ui.output();
                if s.is_empty() {
                    self.ui.status = "Unhide the layer before saving".into()
                } else if let Some(file) = dialog(
                    h,
                    false,
                    if s.starts_with("<svg ") {
                        "svg"
                    } else {
                        "html"
                    },
                ) {
                    self.ui.status = match formats::atomic(&file, s.as_bytes()) {
                        Ok(_) => format!("Code saved to {}", file_title(&file)),
                        Err(err) => err.to_string(),
                    }
                }
            }
            CopyCode => {
                let s = self.ui.output();
                self.ui.status = if s.is_empty() {
                    "Unhide the layer before copying".into()
                } else if copy_code(h, &s) {
                    format!("Copied {} bytes of markup", s.len())
                } else {
                    "Clipboard unavailable".into()
                };
            }
            CheckPage => {
                let issues = formats::checks(&self.ui.scene.root);
                let msg = if issues.is_empty() {
                    "No clipping or missing bindings found by the basic checks. Test the output in your browser.".into()
                } else {
                    issues.join("\n")
                };
                MessageBoxW(
                    h,
                    wide(&msg).as_ptr(),
                    w!("HTML checks"),
                    MB_ICONINFORMATION,
                );
            }
            Browser => {
                let path = self.recovery.with_file_name("preview.html");
                match formats::atomic(&path, formats::page(&self.ui.scene.root).as_bytes()) {
                    Ok(_) => {
                        use std::os::windows::ffi::OsStrExt;
                        let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
                        let opened = windows_sys::Win32::UI::Shell::ShellExecuteW(
                            h,
                            w!("open"),
                            name.as_ptr(),
                            null(),
                            null(),
                            SW_SHOWNORMAL,
                        );
                        self.ui.status = if opened as usize > 32 {
                            "Opened exported markup in default viewer".into()
                        } else {
                            "No HTML viewer configured".into()
                        }
                    }
                    Err(err) => self.ui.status = err.to_string(),
                }
            }
            Export => {
                let issues = formats::checks(&self.ui.scene.root);
                if !issues.is_empty()
                    && MessageBoxW(
                        h,
                        wide(&format!(
                            "{}\n\nExport with these warnings?",
                            issues.join("\n")
                        ))
                        .as_ptr(),
                        w!("HTML checks"),
                        MB_YESNO | MB_ICONWARNING,
                    ) != IDYES
                {
                    return;
                }
                if let Some(file) = dialog(h, false, "html") {
                    self.ui.status =
                        match formats::atomic(&file, formats::page(&self.ui.scene.root).as_bytes())
                        {
                            Ok(_) => "HTML exported".into(),
                            Err(e) => format!("Export failed: {e}"),
                        }
                }
            }
            Open | New | NewGrid => {
                if !self.confirm_replace(h) {
                    return;
                }
                let mut path = None;
                let root = if cmd == NewGrid {
                    layout::starter()
                } else if cmd == New {
                    scene::blank()
                } else {
                    let Some(file) = dialog(h, true, "fern") else {
                        return;
                    };
                    match formats::open(&file) {
                        Ok(n) => {
                            if file
                                .extension()
                                .is_some_and(|e| e.eq_ignore_ascii_case("fern"))
                            {
                                path = Some(file)
                            } else if file.extension().is_some_and(|e|e.eq_ignore_ascii_case("html")||e.eq_ignore_ascii_case("htm")) &&
                            MessageBoxW(h,w!("Open as an editable design?\n\nOnly supported geometry, text, links, controls and SVG are converted. Normal flow, intrinsic defaults, body styles, inline markup and form behavior can change. Grid cells fill their track. Text heights become minimums.\n\nIDs, scripts, handlers, media, input values and external resources are omitted. Keep the original file and review at each target width."),w!("HTML import limits"),MB_OKCANCEL|MB_ICONINFORMATION)!=IDOK {
                                return;
                            }
                            n
                        }
                        Err(e) => {
                            MessageBoxW(
                                h,
                                wide(&e.to_string()).as_ptr(),
                                w!("Could not open design"),
                                MB_ICONERROR,
                            );
                            return;
                        }
                    }
                };
                if self.recovery.exists()
                    && std::fs::copy(
                        &self.recovery,
                        self.recovery.with_extension("before-open.fern"),
                    )
                    .is_err()
                {
                    self.ui.status = "Could not back up the previous recovery".into();
                    return;
                }
                let (w, height) = (self.ui.w, self.ui.h);
                let clipboard = self.ui.take_clipboard();
                self.ui = Studio::new(root);
                self.ui.set_clipboard(clipboard);
                self.ui.size(w, height);
                self.target = path;
                if let Some(file) = &self.target {
                    self.ui.title = file_title(file)
                } else if cmd == Open {
                    self.ui.status = "Imported editable reference • check layout".into()
                }
                self.saved = if cmd == NewGrid || cmd == Open && self.target.is_none() {
                    u64::MAX
                } else {
                    0
                };
                self.last_recovery = u64::MAX;
                SetTimer(h, 1, 650, None);
            }
            Color(text) => {
                let old = self.ui.scene.current().p.clone();
                if old.locked {
                    return;
                }
                let mut cc = CHOOSECOLORW {
                    lStructSize: size_of::<CHOOSECOLORW>() as _,
                    hwndOwner: h,
                    lpCustColors: self.colors.as_mut_ptr(),
                    rgbResult: rgb(if text {
                        old.ink
                    } else {
                        old.fill.unwrap_or(0xffffff)
                    }),
                    Flags: CC_FULLOPEN | CC_RGBINIT,
                    ..Default::default()
                };
                if ChooseColorW(&mut cc) != 0 {
                    let v = rgb(cc.rgbResult);
                    if text {
                        self.ui.scene.props().ink = v
                    } else {
                        self.ui.scene.props().fill = Some(v)
                    }
                    self.ui.scene.changed(old)
                }
            }
            _ => self.ui.action(cmd),
        }
        self.repaint(h)
    }
    unsafe fn key(&mut self, h: HWND, key: u16) {
        use Action::*;
        if key == VK_ESCAPE {
            self.ui.drop_kind = None;
            self.ui.escape();
            ReleaseCapture();
            self.repaint(h);
            return;
        }
        if self.ui.dragging() || self.ui.drop_kind.is_some() {
            return;
        }
        let shift = down(VK_SHIFT);
        let cmd = if down(VK_CONTROL) {
            match key {
                65 => Board,
                67 if shift => CopyCode,
                67 => Copy,
                88 => Cut,
                86 => Paste,
                68 => Duplicate,
                90 if !shift => Undo,
                89 | 90 => Redo,
                83 if shift => SaveAs,
                83 => Save,
                79 => Open,
                78 => New,
                69 => Export,
                219 => Arrange(if shift { -100000 } else { -1 }),
                221 => Arrange(if shift { 100000 } else { 1 }),
                _ => return,
            }
        } else {
            match key {
                VK_DELETE => Remove,
                VK_SPACE => {
                    self.ui.space = true;
                    return;
                }
                VK_LEFT | VK_RIGHT | VK_DOWN | VK_UP => {
                    let step = if shift { 10. } else { 1. };
                    let delta = |a, b| {
                        if key == a {
                            step
                        } else if key == b {
                            -step
                        } else {
                            0.
                        }
                    };
                    self.ui
                        .nudge(delta(VK_RIGHT, VK_LEFT), delta(VK_DOWN, VK_UP));
                    self.repaint(h);
                    return;
                }
                72 => Tool(true),
                86 => Tool(false),
                70 => Focus,
                48 => Fit,
                49 => Actual,
                80 => Preview,
                VK_RETURN => Edit(Field::Label),
                _ => return,
            }
        };
        self.command(h, cmd, rect(self.ui.w - 228., 152., 208., 30.))
    }
    unsafe fn event(&mut self, h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
        let rev = self.ui.scene.revision;
        let pt = position(l);
        match msg {
            WM_ERASEBKGND => return Some(1),
            WM_SIZE => {
                if w != SIZE_MINIMIZED as usize {
                    self.ui.finish(true);
                    self.end_field(h, true);
                    self.ui.size((l & 65535) as f32, ((l >> 16) & 65535) as f32);
                    self.repaint(h)
                }
            }
            WM_PAINT => self.paint(h),
            WM_LBUTTONDOWN | WM_MBUTTONDOWN => {
                self.end_field(h, true);
                SetFocus(h);
                if let Some((r, cmd)) = self.ui.command_at(pt) {
                    if let Action::Add(k) = cmd {
                        self.ui.drop_kind = Some(k);
                        if IsWindowVisible(h) != 0 {
                            SetCapture(h);
                            SetCursor(LoadCursorW(null_mut(), IDC_CROSS));
                        }
                    } else {
                        self.command(h, cmd, r)
                    }
                } else {
                    self.ui.down(pt, msg == WM_MBUTTONDOWN, down(VK_CONTROL));
                    if self.ui.dragging() && IsWindowVisible(h) != 0 {
                        SetCapture(h);
                    }
                    self.repaint(h)
                }
            }
            WM_LBUTTONDBLCLK => {
                if self.ui.double(pt) {
                    let r = self.ui.selection();
                    self.start_field(
                        h,
                        Field::Label,
                        rect(
                            r.x.max(self.ui.area.x),
                            r.y.max(self.ui.area.y),
                            r.w.clamp(160., 500.),
                            30.,
                        ),
                    )
                } else if let Some((r, cmd)) = self.ui.command_at(pt) {
                    self.command(h, cmd, r)
                }
                self.repaint(h)
            }
            WM_MOUSEMOVE => {
                if (self.ui.dragging() || self.ui.drop_kind.is_some()) && w & 17 == 0 {
                    self.ui.drop_kind = None;
                    self.ui.finish(false);
                    ReleaseCapture();
                    self.repaint(h)
                } else if let Some(r) = self.ui.moving(pt, down(VK_SHIFT)) {
                    self.damage(h, r)
                }
            }
            WM_LBUTTONUP | WM_MBUTTONUP => {
                if self.ui.dragging() {
                    self.ui.moving(pt, down(VK_SHIFT));
                }
                self.ui.drop_at(pt);
                self.ui.finish(false);
                ReleaseCapture();
                self.repaint(h)
            }
            WM_CAPTURECHANGED | WM_CANCELMODE | WM_KILLFOCUS => {
                self.ui.space = false;
                self.ui.drop_kind = None;
                if self.ui.dragging() {
                    self.ui.finish(false);
                    self.repaint(h)
                }
            }
            WM_MOUSEWHEEL => {
                self.end_field(h, true);
                let mut screen = POINT {
                    x: pt.0 as _,
                    y: pt.1 as _,
                };
                ScreenToClient(h, &mut screen);
                self.ui.wheel(
                    (screen.x as f32, screen.y as f32),
                    (w >> 16) as i16 as f32 / 120.,
                    down(VK_CONTROL),
                );
                self.repaint(h)
            }
            WM_KEYDOWN => self.key(h, w as u16),
            WM_KEYUP if w == VK_SPACE as usize => self.ui.space = false,
            WM_COMMAND if (w >> 16) == EN_KILLFOCUS as usize => self.end_field(h, true),
            WM_APP => self.end_field(h, w != 0),
            WM_TIMER if w == 1 => {
                if !self.ui.dragging() {
                    KillTimer(h, 1);
                    self.recover();
                    self.repaint(h)
                }
            }
            WM_CLOSE => {
                self.end_field(h, true);
                self.ui.finish(false);
                if !self.recover() && self.saved != self.ui.scene.revision {
                    MessageBoxW(
                        h,
                        w!("Save your project to a writable location first."),
                        w!("Recovery failed"),
                        MB_ICONERROR,
                    );
                    return Some(0);
                }
                DestroyWindow(h);
            }
            _ => return None,
        }
        if self.ui.scene.revision != rev && msg != WM_CLOSE {
            SetTimer(h, 1, 650, None);
            if self.last_recovery != self.ui.scene.revision {
                self.ui.status = "Editing  •  local recovery pending".into()
            }
        }
        Some(0)
    }
}
fn file_title(path: &File) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
thread_local! {static STATE:RefCell<Option<Window>>=const{RefCell::new(None)};}
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m == WM_DESTROY {
        PostQuitMessage(0);
        return 0;
    }
    if m == WM_GETMINMAXINFO {
        let limits = &mut *(l as *mut MINMAXINFO);
        limits.ptMinTrackSize = POINT { x: 890, y: 650 };
        return 0;
    }
    // Common dialogs and capture changes can dispatch nested messages.
    let handled = STATE.with(|state| {
        state
            .try_borrow_mut()
            .ok()
            .and_then(|mut slot| slot.as_mut()?.event(h, m, w, l))
    });
    handled.unwrap_or_else(|| DefWindowProcW(h, m, w, l))
}

unsafe fn memory() -> usize {
    let mut info = PROCESS_MEMORY_COUNTERS::default();
    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    info.cb = size;
    K32GetProcessMemoryInfo(GetCurrentProcess(), &mut info, size);
    info.WorkingSetSize / 1024
}
unsafe fn bench(dir: &File, started: Instant) -> formats::Result<()> {
    let screen = GetDC(null_mut());
    let mut p = Paint::new(screen, 1440, 900);
    ReleaseDC(null_mut(), screen);
    let mut ui = Studio::new(scene::example());
    ui.draw(&mut p, None);
    let startup = started.elapsed().as_secs_f64() * 1000.;
    let working = memory();
    if !p.snapshot(&dir.join("native.png")) {
        return Err("Could not save frame".into());
    }
    ui.action(Action::Pick(vec![6]));
    ui.action(Action::Focus);
    ui.draw(&mut p, None);
    p.snapshot(&dir.join("focus.png"));
    verify::assets(dir, &mut p)?;
    verify::responsive(dir, &mut p)?;
    verify::workflow(dir, &mut p)?;
    let mixed_ms = verify::mixed(&mut p);
    let (first_text, cached_text) = verify::paragraphs();
    let mut root = scene::blank();
    for i in 0..1000 {
        let mut node = scene::Node::new(
            scene::Kind::Box,
            rect((i % 40) as f32 * 30., (i / 40) as f32 * 31., 25., 25.),
            "Tile",
        );
        node.p.fill = Some(scene::PALETTE[i % 10]);
        node.p.corners = [6.; 4];
        root.children.push(node)
    }
    let mut ui = Studio::new(root);
    ui.draw(&mut p, None);
    let start = Instant::now();
    for _ in 0..12 {
        ui.draw(&mut p, None)
    }
    let redraw = start.elapsed().as_secs_f64() * 1000. / 12.;
    let r = ui.scene.root.world(&[999]).scale(ui.zoom).at(ui.origin);
    let pt = (r.x + 7., r.y + 7.);
    ui.down(pt, false, false);
    ui.draw(&mut p, None);
    if ui.scene.selected != [999] {
        return Err("Hit test failed".into());
    }
    let mut timings = Vec::with_capacity(600);
    for i in 0..600 {
        let start = Instant::now();
        let dirty = ui
            .moving(
                (pt.0 - 8. - ((i % 50) as f32 - 25.).abs(), pt.1 - 14.),
                false,
            )
            .unwrap();
        ui.draw(&mut p, Some(dirty));
        ui.draw_code(&mut p, false);
        timings.push(start.elapsed().as_secs_f64() * 1000.)
    }
    ui.finish(false);
    if ui.scene.revision != 1 {
        return Err("Drag should commit once".into());
    }
    ui.action(Action::Undo);
    if ui.scene.root.world(&[999]).x != 1170. {
        return Err("Undo mismatch".into());
    }
    ui.action(Action::Redo);
    let file = dir.join("bench.fern");
    formats::save(&file, &ui.scene.root)?;
    if formats::open(&file)? != ui.scene.root {
        return Err("Reopen mismatch".into());
    }
    let html = formats::page(&ui.scene.root);
    let file = dir.join("bench.html");
    formats::atomic(&file, html.as_bytes())?;
    if formats::page(&formats::open(&file)?) != html {
        return Err("HTML round trip failed".into());
    }
    // Time reflow separately from Windows drawing and the code pane.
    ui.scene.root.p.grid = Some(layout::Grid::default());
    let mut flow = Vec::with_capacity(600);
    for i in 0..600 {
        ui.scene.viewport = [390, 615, 616, 768, 911, 1200][i % 6];
        let timer = Instant::now();
        ui.scene.layout();
        std::hint::black_box(&ui.scene.root);
        flow.push(timer.elapsed().as_secs_f64() * 1000.);
    }
    flow.sort_by(f64::total_cmp);
    timings.sort_by(f64::total_cmp);
    let report = serde_json::json!({
    "ok":true, "mixed_full_redraw_mean_ms":mixed_ms,
    "paragraphs_1000_first_layout_ms":first_text,"paragraphs_1000_cached_layout_mean_ms":cached_text,
    "live_code":true, "layers":1000,"frames":600,
    "working_set_initial_kib":working,"working_set_after_export_kib":memory(),
    "first_offscreen_draw_ms":startup,"full_redraw_mean_ms":redraw,
    "drag_damage_p50_ms":timings[300],"drag_damage_p95_ms":timings[570],
    "drag_damage_max_ms":timings[599],"grid_reflow_p95_ms":flow[570]
    });
    std::fs::write(
        dir.join("native-report.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(())
}
unsafe fn start(started: Instant) -> formats::Result<()> {
    let dir = std::env::current_exe()?
        .parent()
        .unwrap()
        .join("NativeWorkspace");
    std::fs::create_dir_all(&dir)?;
    let smoke = std::env::args().any(|a| a == "--self-test");
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join(if smoke { "smoke.lock" } else { "editor.lock" }))?;
    lock.try_lock()
        .map_err(|_| "This native workspace is already open")?;
    if smoke {
        bench(&dir, started)?
    }
    let recovery = dir.join(if smoke {
        "window-smoke.fern"
    } else {
        "recovery.fern"
    });
    let restored = !smoke && recovery.exists();
    let root = if smoke {
        scene::blank()
    } else if restored {
        formats::open(&recovery)?
    } else {
        scene::example()
    };
    let mut app = Window::new(root, recovery);
    if restored {
        app.saved = u64::MAX;
        app.ui.status = "Recovered session".into()
    }
    let instance = GetModuleHandleW(null());
    let cls = WNDCLASSW {
        style: CS_DBLCLKS | CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(proc),
        hInstance: instance,
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        lpszClassName: w!("FernfoldRustStudio"),
        ..Default::default()
    };
    if RegisterClassW(&cls) == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    STATE.with(|s| s.replace(Some(app)));
    let hwnd = CreateWindowExW(
        0,
        cls.lpszClassName,
        w!("Fernfold  /  Native studio"),
        WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        1440,
        900,
        null_mut(),
        null_mut(),
        instance,
        null(),
    );
    if hwnd.is_null() {
        return Err(std::io::Error::last_os_error().into());
    }
    if smoke {
        let result = verify::window(hwnd);
        DestroyWindow(hwnd);
        STATE.with(|s| s.take());
        result?;
        let file = dir.join("native-report.json");
        let mut report: serde_json::Value = serde_json::from_slice(&std::fs::read(&file)?)?;
        report["window_messages"] = serde_json::json!(true);
        std::fs::write(file, serde_json::to_vec_pretty(&report)?)?;
        return Ok(());
    }
    ShowWindow(hwnd, SW_MAXIMIZE);
    UpdateWindow(hwnd);
    let mut msg = MSG::default();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        if msg.hwnd != hwnd
            && msg.message == WM_KEYDOWN
            && matches!(msg.wParam as u16, VK_RETURN | VK_ESCAPE | VK_TAB)
            && !(msg.wParam == VK_RETURN as usize
                && down(VK_SHIFT)
                && GetWindowLongW(msg.hwnd, GWL_STYLE) & ES_MULTILINE != 0)
        {
            SendMessageW(
                hwnd,
                WM_APP,
                usize::from(msg.wParam != VK_ESCAPE as usize),
                0,
            );
            continue;
        }
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    STATE.with(|s| s.take());
    Ok(())
}
fn main() {
    let started = Instant::now();
    unsafe {
        let mut gd = 0;
        let options = GdiplusStartupInput {
            GdiplusVersion: 1,
            ..Default::default()
        };
        if GdiplusStartup(&mut gd, &options, null_mut()) != 0 {
            return;
        }
        if let Err(err) = start(started) {
            if std::env::args().any(|a| a == "--self-test") {
                if let Ok(exe) = std::env::current_exe() {
                    let _ = std::fs::write(exe.with_extension("error.log"), err.to_string());
                }
                std::process::exit(1)
            }
            MessageBoxW(
                null_mut(),
                wide(&err.to_string()).as_ptr(),
                w!("Fernfold"),
                MB_ICONERROR,
            );
        }
        GdiplusShutdown(gd)
    }
}
