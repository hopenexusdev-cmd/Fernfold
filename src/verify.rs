//! Runs only on disposable data under --self-test. No UI input is sent to other apps.
use super::*;
use scene::{Kind, Node, *};

pub fn assets(dir: &File, p: &mut Paint) -> formats::Result<()> {
    let mut ui = Studio::new(blank());
    ui.action(Action::Pen);
    let path = [
        (112., 230.),
        (220., 90.),
        (470., 210.),
        (670., 120.),
        (940., 212.),
    ];
    let s = ui.zoom;
    let origin = ui.origin;
    let px = |(x, y): Point| (origin.0 + x * s, origin.1 + y * s);
    ui.down(px(path[0]), false, false);
    for q in &path[1..] {
        ui.moving(px(*q), false);
    }
    ui.finish(false);
    ui.action(Action::Smooth(true));
    let before = ui.output();
    let n = ui.scene.current();
    let a = n.p.controls[1][0];
    let r = ui.selection();
    let handle = (r.x + a.0 * r.w, r.y + a.1 * r.h);
    ui.down(handle, false, false);
    ui.moving((handle.0 + 12., handle.1 + 35.), false);
    let during = ui.output();
    ui.finish(false);
    if before == during || during != ui.output() {
        return Err("Curve handle did not update live code".into());
    }
    ui.action(Action::Undo);
    if before != ui.output() {
        return Err("Curve history failed".into());
    }
    ui.action(Action::Redo);
    let mut group = Node::new(Kind::Section, rect(100., 335., 960., 290.), "Contact");
    for (kind, r, t, binding) in [
        (
            Kind::Text,
            rect(36., 16., 600., 48.),
            "Send a note & stay in touch",
            "",
        ),
        (Kind::Input, rect(36., 86., 290., 48.), "Your name", "user"),
        (
            Kind::Select,
            rect(356., 86., 210., 48.),
            "Personal|Work",
            "category",
        ),
        (
            Kind::Button,
            rect(610., 86., 184., 48.),
            "Continue",
            "#next",
        ),
        (
            Kind::Check,
            rect(36., 170., 250., 42.),
            "Keep in touch",
            "opt-in",
        ),
        (Kind::Radio, rect(356., 170., 162., 42.), "Yes", "reply"),
        (Kind::Radio, rect(556., 170., 162., 42.), "No", "reply"),
        (Kind::Box, rect(824., 60., 100., 124.), "Fold", ""),
    ] {
        let mut n = Node::new(kind, r, t);
        n.p.binding = binding.into();
        if kind == Kind::Box {
            n.p.polygon = vec![(0., 0.), (1., 0.), (0.68, 0.5), (1., 1.), (0., 1.)]
        }
        group.children.push(n)
    }
    ui.scene.add(vec![], group);
    ui.action(Action::Pick(vec![0]));
    ui.action(Action::SetMode(studio::Mode::Shape));
    ui.draw(p, None);
    p.snapshot(&dir.join("curve.png"));
    std::fs::write(dir.join("selection.txt"), ui.output())?;
    ui.action(Action::Source(1));
    std::fs::write(dir.join("curve.svg"), ui.output())?;
    ui.action(Action::Source(2));
    let page = ui.output();
    if page != formats::page(&ui.scene.root)
        || !page.contains(&during)
        || !formats::checks(&ui.scene.root).is_empty()
    {
        return Err("Browser and editor code paths disagree".into());
    }
    let expected: Vec<_> = ui.scene.root.children[0]
        .p
        .segments()
        .map(|c| crate::curves::mapped(c, ui.scene.root.children[0].p.r))
        .collect();
    std::fs::write(dir.join("geometry.json"), serde_json::to_vec(&expected)?)?;
    std::fs::write(dir.join("page.html"), page)?;
    let imported = formats::open(&dir.join("page.html"))?;
    if imported.children.len() != 2
        || imported.children[0].p.controls.len() != 4
        || imported.children[1].children.len() != 8
    {
        return Err("HTML reimport failed".into());
    }
    std::fs::write(dir.join("reopened.html"), formats::page(&imported))?;
    ui.action(Action::Source(1));
    ui.action(Action::Pick(vec![1]));
    std::fs::write(dir.join("card.html"), ui.output())?;
    Ok(())
}
pub fn mixed(p: &mut Paint) -> f64 {
    let mut root = blank();
    for i in 0..1000 {
        let k = [
            Kind::Text,
            Kind::Button,
            Kind::Input,
            Kind::Box,
            Kind::Ellipse,
        ][i % 5];
        let mut n = Node::new(
            k,
            rect((i % 25) as f32 * 48., (i / 25) as f32 * 19., 46., 17.),
            "Item",
        );
        n.p.font = 10.;
        root.children.push(n)
    }
    let mut ui = Studio::new(root);
    ui.action(Action::Pick(vec![0]));
    ui.draw(p, None);
    let start = Instant::now();
    for _ in 0..10 {
        ui.draw(p, None)
    }
    start.elapsed().as_secs_f64() * 100.
}
pub unsafe fn window(h: HWND) -> formats::Result<()> {
    fn update<R>(f: impl FnOnce(&mut Window) -> R) -> R {
        STATE.with(|s| f(s.borrow_mut().as_mut().unwrap()))
    }
    let mut bounds = RECT::default();
    GetClientRect(h, &mut bounds);
    let paint = || {
        update(|state| {
            let dc = GetDC(h);
            let mut buffer = Paint::new(dc, bounds.right, bounds.bottom);
            state.ui.draw(&mut buffer, None);
            ReleaseDC(h, dc);
        })
    };
    let xy = |(x, y): Point| x.round() as isize | ((y.round() as isize) << 16);
    let button = |act: Action| -> formats::Result<()> {
        paint();
        let q = update(|s| s.ui.buttons.iter().find(|b| b.1 == act).map(|b| b.0))
            .ok_or("Missing native action")?;
        let at = xy((q.x + q.w / 2., q.y + q.h / 2.));
        SendMessageW(h, WM_LBUTTONDOWN, 1, at);
        SendMessageW(h, WM_LBUTTONUP, 0, at);
        Ok(())
    };
    button(Action::Add(Kind::Section))?;
    button(Action::Add(Kind::Button))?;
    if !update(|s| s.ui.scene.selected == [0, 0]) {
        return Err("Native section insert failed".into());
    }
    button(Action::Edit(Field::Label))?;
    let edit = update(|s| s.field.map(|(e, _)| e)).ok_or("No native text input")?;
    SetWindowTextW(edit, w!("Test action"));
    SendMessageW(h, WM_APP, 1, 0);
    let r = update(|s| s.ui.selection());
    let pt = (r.x + r.w / 2., r.y + r.h / 2.);
    SendMessageW(h, WM_LBUTTONDOWN, 1, xy(pt));
    SendMessageW(h, WM_MOUSEMOVE, 1, xy((pt.0 + 25., pt.1 + 15.)));
    SendMessageW(h, WM_LBUTTONUP, 0, xy((pt.0 + 25., pt.1 + 15.)));
    let moved = update(|s| s.ui.selection());
    if moved.x <= r.x || !update(|s| s.ui.output().contains("Test action")) {
        return Err("Native drag or inline edit failed".into());
    }
    button(Action::Undo)?;
    if update(|s| s.ui.selection()) != r {
        return Err("Native undo failed".into());
    }
    button(Action::Redo)?;
    button(Action::Copy)?;
    button(Action::Paste)?;
    button(Action::Remove)?;
    SendMessageW(h, WM_TIMER, 1, 0);
    if !update(|s| formats::open(&s.recovery).ok().as_ref() == Some(&s.ui.scene.root)) {
        return Err("Native recovery mismatch".into());
    }
    Ok(())
}
