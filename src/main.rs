#![windows_subsystem = "windows"]
mod document;
use document::{Document, Editor, Result};
use serde_json::{json, Value};
use std::{borrow::Cow, path::PathBuf};
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};
use windows_sys::Win32::UI::Controls::Dialogs::*;
use wry::{http::Response, WebContext, WebViewBuilder};
fn dialog(open: bool, html: bool) -> Option<PathBuf> {
    let mut buf = vec![0u16; 32768];
    let ext = if html { "html" } else { "canvas" };
    let filter: Vec<u16> = format!("Canvas (*.{ext})\0*.{ext}\0\0")
        .encode_utf16()
        .collect();
    let suffix: Vec<u16> = format!("{ext}\0").encode_utf16().collect();
    // Native dialogs borrow the UTF-16 buffers only for the duration of the call.
    unsafe {
        let mut d: OPENFILENAMEW = std::mem::zeroed();
        d.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        d.lpstrFile = buf.as_mut_ptr();
        d.nMaxFile = buf.len() as u32;
        d.lpstrFilter = filter.as_ptr();
        d.lpstrDefExt = suffix.as_ptr();
        d.Flags = OFN_NOCHANGEDIR
            | OFN_PATHMUSTEXIST
            | OFN_EXPLORER
            | if open {
                OFN_FILEMUSTEXIST
            } else {
                OFN_OVERWRITEPROMPT
            };
        let ok = if open {
            GetOpenFileNameW(&mut d)
        } else {
            GetSaveFileNameW(&mut d)
        };
        if ok == 0 {
            return None;
        }
    }
    let p = PathBuf::from(String::from_utf16_lossy(
        &buf[..buf.iter().position(|v| *v == 0)?],
    ));
    if p.extension()?.to_str()?.eq_ignore_ascii_case(ext) {
        Some(p)
    } else {
        None
    }
}
fn main() {
    if let Err(e) = start() {
        let _ = std::fs::write("canvas-startup.log", e.to_string());
    }
}
fn start() -> Result<()> {
    let root = std::env::current_exe()?.parent().unwrap().to_owned();
    let data = root.join("Workspace");
    std::fs::create_dir_all(&data)?;
    let smoke = std::env::args().any(|a| a == "--self-test");
    let recovery = data.join(if smoke {
        "smoke.canvas"
    } else {
        "recovery.canvas"
    });
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(data.join(if smoke { "smoke.lock" } else { "editor.lock" }))?;
    if lock.try_lock().is_err() {
        return Err("Fernfold is already running in this workspace".into());
    }
    let mut editor = Editor::default();
    if recovery.exists() && !smoke {
        match Document::open(&recovery) {
            Ok(d) => editor.doc = d,
            Err(_) => {
                std::fs::rename(
                    &recovery,
                    data.join(format!("unreadable-{:?}.canvas", std::process::id())),
                )?;
            }
        }
    }
    let events = EventLoopBuilder::<String>::with_user_event().build();
    let proxy = events.create_proxy();
    let window = WindowBuilder::new()
        .with_title("Fernfold   /   Local design studio")
        .with_visible(!smoke)
        .with_maximized(!smoke)
        .with_inner_size(tao::dpi::LogicalSize::new(1420, 900))
        .build(&events)?;
    let mut context = WebContext::new(Some(data.join("WebView")));
    let view = WebViewBuilder::new_with_web_context(&mut context)
        .with_custom_protocol("studio".into(), move |_, req| {
            let (kind, body): (&str, &'static [u8]) = match req.uri().path() {
                "/" => (
                    "text/html; charset=utf-8",
                    include_bytes!("../assets/index.html"),
                ),
                "/app.js" => ("application/javascript", include_bytes!("../assets/app.js")),
                "/pack.js" => (
                    "application/javascript",
                    include_bytes!(concat!("../assets/", env!("CANVAS_PACK"))),
                ),
                "/screens.json" => (
                    "application/json",
                    include_bytes!(concat!("../assets/", env!("CANVAS_SCREENS"))),
                ),
                _ => ("text/plain", b""),
            };
            Response::builder()
                .header("Content-Type", kind)
                .header("Cache-Control", "no-store")
                .body(Cow::Borrowed(body))
                .unwrap()
        })
        .with_navigation_handler(|url| {
            url == "http://studio.localhost/"
                || url == "studio://localhost/"
                || url == "about:srcdoc"
                || url == "about:blank"
        })
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_ipc_handler(move |r| {
            let _ = proxy.send_event(r.into_body());
        })
        .with_url("studio://localhost/")
        .build(&window)?;
    let mut save_path: Option<PathBuf> = None;
    events.run(move |event, _, flow| {
        let _ = (&window, &lock);
        *flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *flow = ControlFlow::Exit;
            }
            Event::UserEvent(s) => {
                let res = handle(&s, &mut editor, &mut save_path, &recovery, smoke, flow);
                let _ = view.evaluate_script(&format!(
                    "window.receive({})",
                    res.unwrap_or_else(|e| json!({"error":e.to_string()}))
                ));
            }
            _ => {}
        }
    })
}
fn handle(
    s: &str,
    editor: &mut Editor,
    save_path: &mut Option<PathBuf>,
    recovery: &std::path::Path,
    smoke: bool,
    flow: &mut ControlFlow,
) -> Result<Value> {
    let data = recovery.parent().ok_or("Workspace missing")?;
    let v: Value = serde_json::from_str(s)?;
    let op = v["op"].as_str().unwrap_or("");
    let id = u8::try_from(v["id"].as_u64().unwrap_or(0))?;
    if id > 19 {
        return Err("Invalid page".into());
    }
    let mut reload = false;
    let mut note = "";
    match op {
        "ready" => reload = true,
        "edit" | "reset" => {
            editor.edit(id, v["html"].as_str().map(String::from))?;
            editor.doc.save(recovery)?;
            reload = op == "reset";
            note = "Saved locally"
        }
        "undo" | "redo" => {
            editor.step(op == "redo");
            editor.doc.save(recovery)?;
            reload = true
        }
        "save" | "saveAs" => {
            let target = if op == "save" {
                save_path.clone()
            } else {
                None
            };
            if let Some(p) = target.or_else(|| dialog(false, false)) {
                editor.doc.current = id;
                editor.doc.save(&p)?;
                *save_path = Some(p);
                note = "Project saved"
            }
        }
        "open" if smoke => {
            editor.doc = Document::open(recovery)?;
            reload = true;
        }
        "open" => {
            if let Some(p) = dialog(true, false) {
                let d = Document::open(&p)?;
                if recovery.exists() {
                    std::fs::copy(recovery, data.join("before-open.canvas"))?;
                }
                d.save(recovery)?;
                *editor = Editor::default();
                editor.doc = d;
                *save_path = Some(p);
                reload = true;
            }
        }
        "export" => {
            let output = if smoke {
                Some(data.join("smoke-export.html"))
            } else {
                dialog(false, true)
            };
            if let Some(p) = output {
                document::atomic(&p, v["html"].as_str().ok_or("Empty export")?.as_bytes())?;
                note = "HTML exported"
            }
        }
        "test" if smoke => {
            let restored = Document::open(recovery)?;
            if restored.pages != editor.doc.pages {
                return Err("Recovery mismatch".into());
            }
            let mut report = v.clone();
            let html = std::fs::read_to_string(data.join("smoke-export.html")).unwrap_or_default();
            let exported = html.contains("clip-path: polygon(")
                && html.contains("19px")
                && !html.contains("canvasEditing");
            report["exported"] = json!(exported);
            report["ok"] = json!(exported && report["ok"] == true);
            std::fs::write(
                data.join("smoke-report.json"),
                serde_json::to_string_pretty(&report)?,
            )?;
            *flow = ControlFlow::Exit;
        }
        _ => return Err("Unknown action".into()),
    }
    Ok(
        json!({"flags":editor.flags(),"load":if reload{Some(&editor.doc)}else{None},"note":note,"smoke":smoke&&op=="ready","name":save_path.as_ref().and_then(|p|p.file_stem()).and_then(|s|s.to_str())}),
    )
}
