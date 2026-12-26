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
pub fn responsive(dir: &File, p: &mut Paint) -> formats::Result<()> {
    use crate::layout::Grid;
    let mut board = blank();
    board.p.grid = Some(Grid::default());
    board.p.fill = Some(0xeff4f0);
    for (i, name) in ["Fern", "Clover", "Orchid", "Oak", "Iris"]
        .iter()
        .enumerate()
    {
        let mut card = Node::new(Kind::Section, rect(20., 30., 340., 320.), name);
        card.p.grid = Some(Grid {
            minimum: 210,
            padding: 14,
            gap: 12,
        });
        let mut poster = Node::new(Kind::Box, rect(0., 0., 304., 140.), "Tile");
        poster.p.fill = Some([0xbbe098, 0xffbaa1, 0xbbb0ea, 0x8bcfba, 0xffd58b][i]);
        card.children.push(poster);
        let mut title = Node::new(Kind::Text, rect(0., 0., 240., 36.), name);
        title.p.strong = true;
        card.children.push(title);
        if i == 1 {
            let mut c =
                crate::curves::stroke(&[(0., 16.), (80., 1.), (154., 42.), (212., 20.)], 1.)
                    .unwrap();
            c.p.smooth(true);
            card.children.push(c)
        }
        let mut control = Node::new(
            if i == 2 { Kind::Input } else { Kind::Button },
            rect(0., 0., 230., 44.),
            if i == 2 { "Your name" } else { "View details" },
        );
        control.p.binding = if i == 2 { "username" } else { "#details" }.into();
        card.children.push(control);
        board.children.push(card);
    }
    let mut hidden = Node::new(Kind::Text, rect(0., 0., 250., 42.), "Hidden layer");
    hidden.p.hidden = true;
    board.children.insert(1, hidden);
    let file = dir.join("grid.fern");
    formats::save(&file, &board)?;
    let mut ui = Studio::new(formats::open(&file)?);
    if ui.scene.root != board {
        return Err("Grid project round trip failed".into());
    }
    ui.action(Action::Source(2));
    let html = ui.output();
    let page = dir.join("grid.html");
    std::fs::write(&page, &html)?;
    let loaded = formats::open(&page)?;
    if loaded.p.grid != board.p.grid || loaded.children[0].p.grid != board.children[0].p.grid {
        return Err("Grid CSS did not reimport".into());
    }
    std::fs::write(dir.join("grid-reopened.html"), formats::page(&loaded))?;
    fn bounds(n: &Node, base: Point, out: &mut Vec<Rect>) {
        if n.p.hidden {
            return;
        }
        let r = n.frame().at(base);
        out.push(r);
        for child in &n.children {
            bounds(child, r.pos(), out)
        }
    }
    let mut expected = serde_json::Map::new();
    for width in [1440, 1200, 912, 911, 768, 617, 616, 615, 390, 320] {
        ui.action(Action::Viewport(width));
        if ui.scene.revision != 0 || ui.output() != html {
            return Err("Preview mutated the design".into());
        }
        let mut items = vec![];
        bounds(&ui.scene.root, (0., 0.), &mut items);
        expected.insert(width.to_string(), serde_json::to_value(items)?);
        if matches!(width, 1200 | 768 | 390) {
            ui.draw(p, None);
            p.snapshot(&dir.join(format!("grid-{width}.png")));
        }
    }
    std::fs::write(dir.join("grid.json"), serde_json::to_vec(&expected)?)?;
    let mut demo = Studio::new(crate::layout::starter());
    std::fs::write(dir.join("starter.html"), formats::page(&demo.scene.root))?;
    for width in [0, 390] {
        demo.action(Action::Viewport(width));
        demo.draw(p, None);
        p.snapshot(&dir.join(format!("starter-{width}.png")));
    }
    Ok(())
}
pub fn paragraphs() -> (f64, f64) {
    let mut root = blank();
    root.p.grid = Some(crate::layout::Grid::default());
    for i in 0..1000 {
        let mut text = Node::new(
            Kind::Text,
            rect(0., 0., 200., 16.),
            &format!(
                "Field note {i} from the woodland trail. Keep a record of the plants you find."
            ),
        );
        text.p.font = 18.;
        text.p.paragraph = Some(crate::typography::Paragraph::new(18.));
        root.children.push(text);
    }
    let start = Instant::now();
    root.reflow(768.);
    let first = start.elapsed().as_secs_f64() * 1000.;
    let start = Instant::now();
    for _ in 0..100 {
        root.reflow(768.);
        std::hint::black_box(&root);
    }
    (first, start.elapsed().as_secs_f64() * 10.)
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
    button(Action::Board)?;
    button(Action::Layout(true))?;
    button(Action::Viewport(390))?;
    button(Action::Edit(Field::Gap))?;
    let input = update(|s| s.field.map(|(e, _)| e)).ok_or("Missing gap input")?;
    SetWindowTextW(input, w!("24"));
    SendMessageW(h, WM_APP, 1, 0);
    if !update(|s| s.ui.scene.root.frame().w == 390. && s.ui.scene.root.p.grid.unwrap().gap == 24) {
        return Err("Native grid settings failed".into());
    }
    button(Action::Undo)?;
    button(Action::Redo)?;
    button(Action::Preview)?;
    let rev = update(|s| s.ui.scene.revision);
    button(Action::Edit(Field::ViewWidth))?;
    let input = update(|s| s.field.map(|(e, _)| e)).ok_or("Missing width input")?;
    SetWindowTextW(input, w!("615"));
    SendMessageW(h, WM_APP, 1, 0);
    if !update(|s| s.ui.scene.root.frame().w == 615. && s.ui.scene.revision == rev) {
        return Err("Width preview modified the document".into());
    }
    button(Action::Viewport(768))?;
    if update(|s| s.ui.scene.root.frame().w) != 768. {
        return Err("Native tablet preview failed".into());
    }
    button(Action::Preview)?;
    button(Action::Board)?;
    button(Action::Add(Kind::Text))?;
    button(Action::Edit(Field::Label))?;
    let edit = update(|s| s.field.map(|(e, _)| e)).ok_or("Missing paragraph editor")?;
    if GetWindowLongW(edit, GWL_STYLE) & ES_MULTILINE == 0 {
        return Err("Expected a multiline Windows text control".into());
    }
    SetWindowTextW(edit, w!("First line\r\nSecond line"));
    SendMessageW(h, WM_APP, 1, 0);
    button(Action::TextAlign(2))?;
    button(Action::Edit(Field::Leading))?;
    let edit = update(|s| s.field.map(|(e, _)| e)).ok_or("Missing line height editor")?;
    SetWindowTextW(edit, w!("32"));
    SendMessageW(h, WM_APP, 1, 0);
    if !update(|s| {
        s.ui.scene.current().lines.rows == ["First line", "Second line"]
            && s.ui.output().contains("line-height:32px;text-align:right;")
            && s.ui.scene.current().frame().h == 64.
    }) {
        return Err("Native paragraph editing failed".into());
    }
    button(Action::Undo)?;
    button(Action::Redo)?;
    SendMessageW(h, WM_TIMER, 1, 0);
    if !update(|s| formats::open(&s.recovery).ok().as_ref() == Some(&s.ui.scene.root)) {
        return Err("Native recovery mismatch".into());
    }
    Ok(())
}

pub fn workflow(dir: &File, paint: &mut Paint) -> formats::Result<()> {
    // Compare a supported document with the original in a browser before edits.
    let original = r#"<!doctype html><html><head><style>
    * {box-sizing:border-box;margin:0}
    main {width:100%;max-width:1080px;background:#e6f0e8;display:grid;
        grid-template-columns:repeat(auto-fit,minmax(min(100%, 300px),1fr));
        align-items:start;gap:16px;padding:20px;
        font:400 18px 'Segoe UI',sans-serif;color:#194a38;line-height:26px}
    main > p {overflow-wrap:anywhere;white-space:pre-wrap;min-width:0}
    #title {font-size:24px;font-weight:bold;line-height:34px;text-align:center}
    .detail {color:rgb(64, 66, 80);background:white;border-radius:6px}
    </style></head><body><main><p id="title">A field guide to woodland plants</p><p class="detail">Find the quiet places under tall trees. Take a moment to listen to the birds.</p><p>At the end of the trail, turn left to reach the lake.</p></main></body></html>"#;
    let original_path = dir.join("original.html");
    std::fs::write(&original_path, original)?;
    let imported = formats::open(&original_path)?;
    std::fs::write(dir.join("converted.html"), formats::page(&imported))?;
    let source = r#"<!doctype html><html><head><style>
    /* Shared page styles */
    * { box-sizing:border-box; margin:0; }
    main, .stack { display:grid; grid-template-columns:repeat(auto-fit, minmax(min(100%, 340px), 1fr)); padding:16px;gap:16px; border:none; }
    main {width:100%; max-width:1100px;color:#243;background:#eff4f0;font-family:'Segoe UI';font-size:18px;}
    main > .stack { grid-template-columns:repeat(auto-fit,minmax(900px,1fr));background:white;border-radius:18px; }
    .stack p { line-height:26px;color:rgb(24, 68, 58) }
    #caption {color:#174736 !important; font-weight:700;font-size:24px;line-height:32px}
    .poster {position:relative;background:#fdd9b6;width:520px;height:264px;border-radius:22px;border:none}
    .poster input {position:absolute;left:52px;top:146px;width:380px;height:68px;font-size:24px}
    .poster p {position:absolute;left:52px;top:32px;width:390px;font-weight:700;font-size:26px;line-height:36px}
    </style></head><body><main aria-label="Field notes">
    <section class="stack" aria-label="Introduction">
    <p id="caption" style="color:red">A field guide to woodland plants</p>
    <p>Replace this sample.</p>
    <p>Follow the narrow trail through the beech trees and look for a cluster of ferns by the stream.</p>
    </section>
    <section class="poster" aria-label="Mailing list">
    <p>Get field notes in your inbox</p>
    <input name="email" placeholder="Email address">
    </section></main></body></html>"#;
    let path = dir.join("styled.html");
    std::fs::write(&path, source)?;
    let mut ui = Studio::new(formats::open(&path)?);
    let title = &ui.scene.root.children[0].children[0].p;
    if title.ink != 0x174736 || !title.strong || !ui.scene.root.children[1].p.scale_group {
        return Err("Stylesheet cascade or free group import failed".into());
    }
    ui.action(Action::Pick(vec![0, 1]));
    ui.update(Field::Label,"Keep a notebook nearby.\nRecord every detail, even the smallest one.\nLongUnbrokenLeafIdentificationNumber0123456789".into());
    ui.action(Action::TextAlign(1));
    ui.update(Field::Leading, "27".into());
    ui.action(Action::Arrange(1));
    ui.action(Action::Undo);
    ui.action(Action::Redo);
    if !ui.scene.root.children[0].children[2]
        .p
        .label
        .starts_with("Keep")
    {
        return Err("Paragraph reorder failed".into());
    }
    ui.action(Action::Source(2));
    let html = ui.output();
    ui.action(Action::Pick(vec![1]));
    ui.action(Action::Source(1));
    std::fs::write(dir.join("mailing-list.html"), ui.output())?;
    ui.action(Action::Pick(vec![0, 2]));
    ui.action(Action::Source(2));
    let file = dir.join("workflow.fern");
    formats::save(&file, &ui.scene.root)?;
    let project = formats::open(&file)?;
    if project != ui.scene.root || formats::page(&project) != html {
        return Err("Saved project changed responsive code".into());
    }
    let file = dir.join("workflow.html");
    std::fs::write(&file, &html)?;
    let imported = formats::open(&file)?;
    let reopened = formats::page(&imported);
    std::fs::write(dir.join("workflow-reopened.html"), &reopened)?;
    if reopened != html {
        return Err("Reimport changed the generated HTML".into());
    }
    let mut expected = serde_json::Map::new();
    for width in [
        1440, 1100, 1024, 768, 729, 728, 727, 600, 430, 390, 360, 320, 280,
    ] {
        ui.action(Action::Viewport(width));
        let mut items = vec![];
        for path in [
            &[][..],
            &[0],
            &[0, 0],
            &[0, 1],
            &[0, 2],
            &[1],
            &[1, 0],
            &[1, 1],
        ] {
            let root = &ui.scene.root;
            let n = root.get(path).unwrap();
            if n.lines.failed {
                return Err("DirectWrite layout failed".into());
            }
            items.push(serde_json::json!({"box":root.world(path),"lines":n.lines.rows}));
        }
        if ui.output() != html {
            return Err("Width changed live code".into());
        }
        expected.insert(width.to_string(), items.into());
        if matches!(width, 390 | 1100) {
            ui.draw(paint, None);
            paint.snapshot(&dir.join(format!("workflow-{width}.png")));
        }
    }
    std::fs::write(dir.join("workflow.json"), serde_json::to_vec(&expected)?)?;
    Ok(())
}
