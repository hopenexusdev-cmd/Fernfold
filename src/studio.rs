use crate::{paint::Paint, scene::*};
use Kind::*;
pub const SURFACE: u32 = 0xecf1ef;
const MUTED: u32 = 0x60736b;
const LINE: u32 = 0xdbe5df;
const MINT: u32 = 0xe2f2e8;
const BLUE: u32 = 0x4456db;
const LIME: u32 = 0xc7eca9;
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Mode {
    Resize,
    Round,
    Shape,
}
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Field {
    Label,
    X,
    Y,
    W,
    H,
    Font,
    Leading,
    Radius,
    Binding,
    Minimum,
    Gap,
    Padding,
    ViewWidth,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    New,
    NewGrid,
    Open,
    Save,
    SaveAs,
    Export,
    CopyCode,
    SaveCode,
    Code,
    Layout(bool),
    Viewport(u16),
    Source(u8),
    Browser,
    CheckPage,
    Pen,
    Smooth(bool),
    Undo,
    Redo,
    Tool(bool),
    Snap,
    Zoom(f32),
    Fit,
    Actual,
    Pick(Path),
    Parent,
    Board,
    Add(Kind),
    Copy,
    Cut,
    Paste,
    Duplicate,
    Remove,
    Arrange(i32),
    Align(u8),
    SetMode(Mode),
    Reset,
    Fill(Option<u32>),
    Color(bool),
    Bold,
    Wrap(bool),
    TextAlign(u8),
    ScaleGroup(bool),
    Border,
    Hide,
    Lock,
    Edit(Field),
    Focus,
    Preview,
    Tree(bool),
    Collapse(Path),
}
use Action::*;
#[derive(Clone, Copy, Debug, PartialEq)]
enum Grip {
    Pan,
    Move,
    Resize(usize),
    Round(usize),
    Vertex(usize),
    Middle(usize),
    Control(usize, usize),
}
struct Drag {
    start: Point,
    initial: Props,
    original: Option<Props>,
    kind: Grip,
    origin: Point,
    moved: bool,
    reorder: Option<usize>,
}
pub struct Studio {
    pub scene: Scene,
    pub zoom: f32,
    pub origin: Point,
    pub area: Rect,
    pub w: f32,
    pub h: f32,
    pub status: String,
    pub title: String,
    pub mode: Mode,
    pub snap: bool,
    pub pan: bool,
    pub preview: bool,
    pub buttons: Vec<(Rect, Action)>,
    pub layers_scroll: i32,
    layer_count: i32,
    pub right_scroll: f32,
    scroll_limit: f32,
    drag: Option<Drag>,
    clipboard: Option<Node>,
    focus: Option<(Path, Point, f32)>,
    sections: bool,
    folded: Vec<Path>,
    pub hover: Option<Path>,
    pub space: bool,
    pub pen: bool,
    stroke: Vec<Point>,
    pub drop_kind: Option<Kind>,
    pub code: bool,
    pub source: u8,
    pub code_scroll: usize,
    code_lines: usize,
}
impl Studio {
    pub fn take_clipboard(&mut self) -> Option<Node> {
        self.clipboard.take()
    }
    pub fn set_clipboard(&mut self, v: Option<Node>) {
        self.clipboard = v
    }
    pub fn new(root: Node) -> Self {
        let mut ui = Self {
            scene: Scene::new(root),
            zoom: 1.,
            origin: (0., 0.),
            area: Rect::default(),
            w: 0.,
            h: 0.,
            status: "Local workspace".into(),
            title: "Untitled".into(),
            mode: Mode::Resize,
            snap: false,
            pan: false,
            preview: false,
            buttons: vec![],
            layers_scroll: 0,
            layer_count: 0,
            right_scroll: 0.,
            scroll_limit: 0.,
            drag: None,
            clipboard: None,
            focus: None,
            sections: false,
            folded: vec![],
            hover: None,
            space: false,
            pen: false,
            stroke: vec![],
            drop_kind: None,
            code: true,
            source: 0,
            code_scroll: 0,
            code_lines: 0,
        };
        ui.size(1440., 900.);
        ui
    }
    pub fn size(&mut self, w: f32, h: f32) {
        self.w = w;
        self.h = h;
        let (left, right) = if self.preview {
            (0., 0.)
        } else if w < 1160. {
            (198., 238.)
        } else {
            (232., 270.)
        };
        let code_height = if self.code && !self.preview {
            (h * 0.24).clamp(152., 300.).round()
        } else {
            0.
        };
        let strip = if self.scene.root.p.grid.is_some() {
            40.
        } else {
            0.
        };
        self.area = rect(
            left,
            98. + strip,
            (w - left - right).max(1.),
            (h - 130. - code_height - strip).max(1.),
        );
        self.focus = None;
        self.frame_viewport()
    }
    fn frame_viewport(&mut self) {
        self.fit();
        if self.scene.root.p.grid.is_some() && self.scene.viewport != 0 {
            let board = self.scene.root.frame();
            self.zoom = ((self.area.w - 48.) / board.w).clamp(0.03, 1.);
            self.center(board);
            self.origin.1 = self.origin.1.max(self.area.y + 18.);
        }
    }
    // Reveal only a newly chosen layer, never scroll on hover or plain canvas selection.
    fn reveal_grid_item(&mut self) {
        if self.scene.root.p.grid.is_none() || self.scene.selected.is_empty() {
            return;
        }
        let r = self.selection();
        let view = self.area;
        if r.y < view.y || r.y + r.h > view.y + view.h {
            self.origin.1 += if r.h >= view.h - 32. || r.y < view.y {
                view.y + 16. - r.y
            } else {
                view.y + view.h - 16. - r.y - r.h
            };
        }
    }
    pub fn fit(&mut self) {
        let board = self.scene.root.frame();
        self.zoom = ((self.area.w - 64.) / board.w)
            .min((self.area.h - 54.) / board.h)
            .clamp(0.03, 2.);
        self.center(board)
    }
    fn center(&mut self, r: Rect) {
        let a = self.area;
        self.origin = (
            (a.x + a.w / 2. - (r.x + r.w / 2.) * self.zoom).round(),
            (a.y + a.h / 2. - (r.y + r.h / 2.) * self.zoom).round(),
        )
    }
    fn zoom_at(&mut self, z: f32, pt: Point) {
        let old = self.board_point(pt);
        self.zoom = z.clamp(0.025, 8.);
        self.origin = (pt.0 - old.0 * self.zoom, pt.1 - old.1 * self.zoom)
    }
    pub fn board_point(&self, pt: Point) -> Point {
        (
            (pt.0 - self.origin.0) / self.zoom,
            (pt.1 - self.origin.1) / self.zoom,
        )
    }
    fn project(&self, r: Rect) -> Rect {
        r.scale(self.zoom).at(self.origin)
    }
    pub fn selection(&self) -> Rect {
        self.project(self.scene.root.world(&self.scene.selected))
    }
    fn select(&mut self, path: Path) {
        if self.scene.root.get(&path).is_none() {
            return;
        }
        if self
            .focus
            .as_ref()
            .is_some_and(|(p, ..)| !path.starts_with(p))
        {
            self.unfocus()
        }
        if path != self.scene.selected {
            self.mode = Mode::Resize;
            self.code_scroll = 0;
            self.right_scroll = 0.
        }
        self.scene.selected = path;
        self.hover = None
    }
    fn unfocus(&mut self) {
        if let Some((_, origin, z)) = self.focus.take() {
            self.zoom = z;
            self.origin = origin
        }
    }
    fn scope(&self) -> Path {
        self.focus.as_ref().map(|s| s.0.clone()).unwrap_or_default()
    }
    fn parent(&self) -> Path {
        let mut path = self.scene.selected.clone();
        if self.scene.current().p.kind != Section {
            path.pop();
        }
        path
    }
    pub fn code_rect(&self) -> Rect {
        let a = self.area;
        rect(a.x, a.y + a.h, a.w, (self.h - 32. - a.y - a.h).max(0.))
    }
    pub fn output(&self) -> String {
        let n = self.scene.current();
        match self.source {
            2 => crate::formats::page(&self.scene.root),
            0 if !self.scene.selected.is_empty() => {
                crate::formats::in_parent(n, self.scene.in_grid())
            }
            1 if self.scene.in_grid() && n.p.scale_group && n.p.grid.is_none() => {
                crate::formats::in_parent(n, true)
            }
            _ => crate::formats::component(n),
        }
    }
    pub fn command_at(&self, pt: Point) -> Option<(Rect, Action)> {
        self.buttons
            .iter()
            .rev()
            .find(|(r, _)| r.contains(pt))
            .cloned()
    }
    fn hit(&self, pt: Point, under: bool) -> Path {
        let world = self.board_point(pt);
        let pick = self
            .scene
            .root
            .hit(world, &mut usize::from(under))
            .unwrap_or_default();
        if self
            .focus
            .as_ref()
            .is_some_and(|(p, ..)| !pick.starts_with(p))
        {
            self.scope()
        } else {
            pick
        }
    }
    fn grips(&self) -> Vec<(Point, Grip)> {
        if self.scene.selected.is_empty() || self.preview || self.pen {
            return vec![];
        }
        let r = self.selection();
        let p = &self.scene.current().p;
        if p.locked || p.hidden {
            return vec![];
        }
        match self.mode {
            Mode::Resize if self.scene.in_grid() => vec![],
            Mode::Resize if p.grid.is_some() => [3, 7]
                .into_iter()
                .map(|i| (r.edge(i), Grip::Resize(i)))
                .collect(),
            Mode::Resize => (0..8).map(|i| (r.edge(i), Grip::Resize(i))).collect(),
            Mode::Round => (0..4)
                .map(|i| {
                    let (x, y) = r.edge(i * 2);
                    let scale = if self.scene.in_grid() && p.kind == Box {
                        r.w / p.r.w
                    } else {
                        self.zoom * self.scene.root.local_scale(&self.scene.selected)
                    };
                    let d = (10. + p.corners[i] * scale * 0.6).min(r.w.min(r.h) * 0.35);
                    (
                        (
                            x + if i == 0 || i == 3 { d } else { -d },
                            y + if i < 2 { d } else { -d },
                        ),
                        Grip::Round(i),
                    )
                })
                .collect(),
            Mode::Shape => {
                let poly = points(p);
                let mut list = vec![];
                if p.kind == Ink {
                    for (i, &(x, y)) in poly.iter().enumerate() {
                        list.push(((r.x + x * r.w, r.y + y * r.h), Grip::Vertex(i)))
                    }
                    for (i, c) in p.segments().enumerate() {
                        let curve = crate::curves::mapped(c, r);
                        list.push((curve[1], Grip::Control(i, 0)));
                        list.push((curve[2], Grip::Control(i, 1)));
                        list.push((crate::curves::at(curve, 0.5), Grip::Middle(i)));
                    }
                    return list;
                }
                for (i, &(x, y)) in poly.iter().enumerate() {
                    let b = poly[(i + 1) % poly.len()];
                    list.push(((r.x + x * r.w, r.y + y * r.h), Grip::Vertex(i)));
                    list.push((
                        (r.x + (x + b.0) * r.w / 2., r.y + (y + b.1) * r.h / 2.),
                        Grip::Middle(i),
                    ));
                }
                list
            }
        }
    }
    pub fn down(&mut self, point: Point, middle: bool, ctrl: bool) {
        self.finish(false);
        if !self.area.contains(point) {
            return;
        }
        let pan = middle || self.pan || self.space;
        if self.pen && !pan && !self.preview {
            let dest = self.parent();
            let node = self.scene.root.get(&dest).unwrap();
            if node.p.r.w >= 6.
                && node.p.r.h >= 6.
                && !node.p.locked
                && !node.p.hidden
                && self
                    .scene
                    .root
                    .world(&dest)
                    .contains(self.board_point(point))
            {
                let r = self.project(self.scene.root.world(&dest));
                let d = 3. * self.zoom * self.scene.root.local_scale(&dest);
                self.stroke.push((
                    point.0.clamp(r.x + d, (r.x + r.w - d).max(r.x + d)),
                    point.1.clamp(r.y + d, (r.y + r.h - d).max(r.y + d)),
                ));
                self.hover = None
            } else {
                self.status = "Draw inside the selected section or choose Board".into()
            }
            return;
        }
        let mut kind = Grip::Pan;
        let mut initial = self.scene.current().p.clone();
        let mut original = None;
        if !pan {
            if self.preview {
                return;
            }
            if let Some((_, g)) = self
                .grips()
                .iter()
                .find(|((x, y), _)| (x - point.0).abs() < 7. && (y - point.1).abs() < 7.)
            {
                kind = *g;
                if let Grip::Middle(i) = kind {
                    let mut poly = points(&initial).to_vec();
                    if poly.len() >= 4096 {
                        return;
                    }
                    if initial.kind == Ink {
                        original = Some(initial);
                        self.scene.props().bisect(i);
                        initial = self.scene.current().p.clone();
                        kind = Grip::Vertex(i + 1)
                    } else {
                        let a = poly[i];
                        let b = poly[(i + 1) % poly.len()];
                        poly.insert(i + 1, ((a.0 + b.0) / 2., (a.1 + b.1) / 2.));
                        self.scene.props().polygon = poly;
                    }
                }
            } else {
                if let Some((path, ..)) = &self.focus {
                    if !self.project(self.scene.root.world(path)).contains(point) {
                        return;
                    }
                }
                let path = self.hit(point, ctrl);
                self.select(path);
                if self.scene.selected.is_empty() || self.scene.current().p.locked {
                    return;
                }
                initial = self.scene.current().p.clone();
                kind = Grip::Move
            }
        }
        self.drag = Some(Drag {
            start: point,
            initial,
            original,
            kind,
            origin: self.origin,
            moved: false,
            reorder: None,
        })
    }
    pub fn moving(&mut self, point: Point, shift: bool) -> Option<Rect> {
        if let Some(&last) = self.stroke.last() {
            if self.stroke.len() >= 4096 {
                return None;
            }
            let r = self.project(self.scene.root.world(&self.parent()));
            let step = 3. * self.zoom * self.scene.root.local_scale(&self.parent());
            let v = (
                point
                    .0
                    .clamp(r.x + step, (r.x + r.w - step).max(r.x + step)),
                point
                    .1
                    .clamp(r.y + step, (r.y + r.h - step).max(r.y + step)),
            );
            if (v.0 - last.0).hypot(v.1 - last.1) < 1.4 {
                return None;
            }
            self.stroke.push(v);
            return Some(
                rect(last.0, last.1, 1., 1.)
                    .union(rect(v.0, v.1, 1., 1.))
                    .pad(step + 2.),
            );
        }
        if self.drag.is_none() {
            let path = if self.area.contains(point) && !self.pan && !self.preview {
                self.hit(point, false)
            } else {
                vec![]
            };
            let new = (!path.is_empty() && path != self.scene.selected).then_some(path);
            if new == self.hover {
                return None;
            }
            let r = |p: &Path| self.project(self.scene.root.world(p)).pad(3.);
            let dirty = match (self.hover.as_ref(), new.as_ref()) {
                (Some(a), Some(b)) => r(a).union(r(b)),
                (Some(a), _) => r(a),
                (_, Some(b)) => r(b),
                _ => return None,
            };
            self.hover = new;
            return Some(dirty);
        }
        let before = self.selection();
        let pointer = self.board_point(point);
        let managed = self.scene.in_grid();
        let scale = self.scene.root.local_scale(&self.scene.selected);
        let zoom = self.zoom * scale;
        let d = self.drag.as_mut().unwrap();
        let dx = point.0 - d.start.0;
        let dy = point.1 - d.start.1;
        if !d.moved && dx.hypot(dy) < 3. {
            return None;
        }
        d.moved = true;
        if d.kind == Grip::Pan {
            self.origin = (d.origin.0 + dx, d.origin.1 + dy);
            return Some(self.area);
        }
        if managed && d.kind == Grip::Move {
            let (&selected, parent) = self.scene.selected.split_last().unwrap();
            let group = self.scene.root.get(parent).unwrap();
            let outer = self.scene.root.world(parent);
            d.reorder = group.children.iter().enumerate().find_map(|(i, c)| {
                (i != selected
                    && !c.p.hidden
                    && c.frame()
                        .scale(self.scene.root.local_scale(parent))
                        .at(outer.pos())
                        .contains(pointer))
                .then_some(i)
            });
            return Some(self.area);
        }
        let step = if self.snap { 8. } else { 1. };
        let delta = |x: f32| (x / zoom / step).round() * step;
        let (mut x, mut y) = (delta(dx), delta(dy));
        let p = self.scene.props();
        let r = d.initial.r;
        match d.kind {
            Grip::Move => {
                if shift {
                    if x.abs() > y.abs() {
                        y = 0.
                    } else {
                        x = 0.
                    }
                }
                p.r = r.at((x, y))
            }
            Grip::Resize(i) => {
                p.r = r;
                if shift && i % 2 == 0 {
                    let sign = if i == 2 || i == 6 { -1. } else { 1. };
                    if x.abs() / r.w > y.abs() / r.h {
                        y = x * r.h / r.w * sign
                    } else {
                        x = y * r.w / r.h * sign
                    }
                }
                p.r.resize(i, x, y)
            }
            Grip::Round(i) => {
                let delta = (if i < 2 { y } else { -y }) + (if i == 0 || i == 3 { x } else { -x });
                let ratio = if managed && p.kind == Box {
                    r.w * zoom / before.w
                } else {
                    1.
                };
                let limit = if p.paragraph.is_some() || p.grid.is_some() {
                    before.w.min(before.h) / zoom
                } else {
                    r.w.min(r.h)
                };
                let radius = (d.initial.corners[i] + delta * ratio / 1.2)
                    .round()
                    .clamp(0., limit / 2.);
                p.corners = d.initial.corners;
                if shift {
                    p.corners = [radius; 4]
                } else {
                    p.corners[i] = radius
                }
            }
            Grip::Control(_, _) | Grip::Vertex(_) if p.kind == Ink => {
                p.clone_from(&d.initial);
                let dx = dx / if managed { before.w } else { r.w * zoom };
                let dy = dy / if managed { before.h } else { r.h * zoom };
                let adjust = |v: &mut Point| {
                    v.0 += dx;
                    v.1 += dy
                };
                match d.kind {
                    Grip::Control(i, j) => adjust(&mut p.controls[i][j]),
                    Grip::Vertex(i) => {
                        adjust(&mut p.polygon[i]);
                        if i > 0 {
                            adjust(&mut p.controls[i - 1][1])
                        }
                        if i < p.controls.len() {
                            adjust(&mut p.controls[i][0])
                        }
                    }
                    _ => (),
                }
                if managed {
                    // Grid items retain their viewBox while handles move inside it.
                    let sx = (p.font / 2. / p.r.w).min(0.5);
                    let sy = (p.font / 2. / p.r.h).min(0.5);
                    for q in p.polygon.iter_mut().chain(p.controls.iter_mut().flatten()) {
                        q.0 = q.0.clamp(sx, 1. - sx);
                        q.1 = q.1.clamp(sy, 1. - sy);
                    }
                } else {
                    p.frame_ink()
                }
            }
            Grip::Vertex(_) | Grip::Middle(_) => {
                if p.polygon.is_empty() {
                    p.polygon = points(&d.initial).to_vec()
                }
                let i = match d.kind {
                    Grip::Vertex(i) => i,
                    Grip::Middle(i) => i + 1,
                    _ => unreachable!(),
                };
                p.polygon[i] = (
                    ((point.0 - before.x) / before.w).clamp(0., 1.),
                    ((point.1 - before.y) / before.h).clamp(0., 1.),
                )
            }
            _ => (),
        }
        self.scene.constrain();
        if self.scene.current().p.grid.is_some() || self.scene.current().p.paragraph.is_some() {
            self.scene.layout();
            return Some(self.area);
        }
        Some(before.union(self.selection()).pad(12.))
    }
    pub fn finish(&mut self, cancel: bool) {
        if !self.stroke.is_empty() {
            let pts = std::mem::take(&mut self.stroke);
            if !cancel {
                let parent = self.parent();
                let r = self.scene.root.world(&parent);
                let scale = self.scene.root.local_scale(&parent);
                let points = pts
                    .into_iter()
                    .map(|pt| {
                        let v = self.board_point(pt);
                        ((v.0 - r.x) / scale, (v.1 - r.y) / scale)
                    })
                    .collect::<Vec<_>>();
                if let Some(n) = crate::curves::stroke(&points, self.zoom * scale) {
                    self.scene.add(parent, n);
                    self.mode = Mode::Resize;
                    self.pen = false;
                    self.code_scroll = 0;
                    self.right_scroll = 0.
                }
            }
            return;
        }
        if let Some(d) = self.drag.take() {
            if d.kind == Grip::Pan {
                if cancel {
                    self.origin = d.origin
                }
            } else if cancel {
                *self.scene.props() = d.original.unwrap_or(d.initial);
                self.scene.layout()
            } else if let Some(i) = d.reorder {
                self.scene
                    .execute(crate::scene::Edit::Move(self.scene.selected.clone(), i));
                self.folded.clear()
            } else {
                self.scene.changed(d.original.unwrap_or(d.initial))
            }
        }
    }
    pub fn dragging(&self) -> bool {
        !self.stroke.is_empty() || self.drag.is_some()
    }
    pub fn double(&mut self, pt: Point) -> bool {
        self.finish(false);
        if self.mode == Mode::Shape {
            for ((x, y), g) in self.grips() {
                if let Grip::Vertex(i) = g {
                    if (pt.0 - x).hypot(pt.1 - y) < 8.
                        && self.scene.current().p.polygon.len()
                            > if self.scene.current().p.kind == Ink {
                                2
                            } else {
                                3
                            }
                    {
                        let p = self.scene.current().p.clone();
                        self.scene.props().polygon.remove(i);
                        if p.kind == Ink {
                            let prop = self.scene.props();
                            let j = i.min(prop.controls.len() - 1);
                            prop.controls.remove(j);
                            prop.frame_ink()
                        }
                        self.scene.changed(p);
                        return false;
                    }
                }
            }
        }
        if self.area.contains(pt) && !self.preview {
            let path = self.hit(pt, false);
            self.select(path);
            return !self.scene.selected.is_empty() && !self.scene.current().p.locked;
        }
        false
    }
    pub fn wheel(&mut self, pt: Point, delta: f32, ctrl: bool) {
        if self.dragging() {
            return;
        }
        if self.code && self.code_rect().contains(pt) {
            self.code_scroll = (self.code_scroll as i32 - (delta * 3.) as i32)
                .clamp(0, self.code_lines.saturating_sub(1) as i32)
                as usize
        } else if pt.0 < self.area.x {
            self.layers_scroll = (self.layers_scroll - (delta * 3.) as i32)
                .clamp(0, self.layer_count.saturating_sub(1).max(0))
        } else if pt.0 > self.area.x + self.area.w {
            self.right_scroll = (self.right_scroll - delta * 48.).clamp(0., self.scroll_limit)
        } else if ctrl {
            self.zoom_at(self.zoom * 1.15f32.powf(delta), pt)
        } else {
            self.origin.1 += delta * 48.
        }
    }
    pub fn nudge(&mut self, x: f32, y: f32) {
        if self.dragging()
            || self.preview
            || self.scene.selected.is_empty()
            || self.scene.current().p.locked
        {
            return;
        }
        if self.scene.in_grid() {
            self.scene.arrange(if x + y > 0. { 1 } else { -1 });
            self.hover = None;
            self.reveal_grid_item();
            return;
        }
        let before = self.scene.current().p.clone();
        self.scene.props().r = before.r.at((x, y));
        self.scene.changed(before)
    }
    fn insert(&mut self, k: Kind, pt: Option<Point>) {
        let mut parent = self.parent();
        if let Some(point) = pt {
            parent = self.hit(point, false);
            if self.scene.root.get(&parent).unwrap().p.kind != Section {
                parent.pop();
            }
        }
        let dest = self.scene.root.get(&parent).unwrap();
        if dest.p.hidden || dest.p.locked || parent.len() >= 30 {
            return;
        }
        let size = match k {
            Section => (320., 220.),
            Box => (160., 110.),
            Ellipse => (120., 120.),
            Text => (225., 47.),
            _ => (180., 44.),
        };
        let x = (dest.p.r.w - size.0) / 2.;
        let y = (dest.p.r.h - size.1) / 2.;
        let pos = if let Some(screen) = pt {
            let p = self.board_point(screen);
            let a = self.scene.root.world(&parent);
            let scale = self.scene.root.local_scale(&parent);
            ((p.0 - a.x) / scale, (p.1 - a.y) / scale)
        } else if parent.is_empty() {
            let i = (dest.children.len() % 7) as f32;
            (x + i * 10., y + i * 10.)
        } else {
            (
                16.,
                dest.children
                    .last()
                    .map(|n| n.p.r.y + n.p.r.h + 12.)
                    .unwrap_or(16.)
                    .min((dest.p.r.h - size.1).max(0.)),
            )
        };
        let label = match k {
            Button => "Continue",
            Input => "Enter text",
            Select => "First|Second",
            Radio => "Choice",
            Check => "Check option",
            _ => k.label(),
        };
        let mut node = Node::new(k, rect(pos.0, pos.1, size.0.min(dest.p.r.w), size.1), label);
        if k == Text {
            node.p.paragraph = Some(crate::typography::Paragraph::new(node.p.font));
        }
        if k == Section {
            node.p.scale_group = true;
        }
        self.scene.add(parent, node);
        if self.scene.root.p.grid.is_some() && self.focus.is_none() {
            self.frame_viewport();
            self.reveal_grid_item()
        }
        self.pen = false;
        self.pan = false;
        self.hover = None;
        self.code_scroll = 0;
        self.right_scroll = 0.;
        self.mode = Mode::Resize;
        self.layers_scroll = 0
    }
    pub fn drop_at(&mut self, pt: Point) {
        if let Some(k) = self.drop_kind.take() {
            if self.area.contains(pt) {
                self.insert(k, Some(pt))
            } else if matches!(self.command_at(pt),Some((_,Add(v))) if v==k) {
                self.insert(k, None)
            }
        }
    }
    pub fn field(&self, f: Field) -> String {
        let nice = |n: f32| ((n * 100.).round() / 100.).to_string();
        let p = &self.scene.current().p;
        match f {
            Field::ViewWidth => {
                if self.scene.viewport == 0 {
                    nice(self.scene.root.p.r.w)
                } else {
                    self.scene.viewport.to_string()
                }
            }
            Field::Minimum => p.grid.unwrap_or_default().minimum.to_string(),
            Field::Gap => p.grid.unwrap_or_default().gap.to_string(),
            Field::Padding => p.grid.unwrap_or_default().padding.to_string(),
            Field::Binding => p.binding.clone(),
            Field::Label => p.label.clone(),
            Field::X => nice(p.r.x),
            Field::Y => nice(p.r.y),
            Field::W => nice(p.r.w),
            Field::H => nice(p.r.h),
            Field::Font => p.font.to_string(),
            Field::Leading => nice(p.paragraph.map_or(0., |a| a.leading)),
            Field::Radius => p.corners[0].to_string(),
        }
    }
    pub fn update(&mut self, f: Field, value: String) {
        if f == Field::ViewWidth {
            if let Ok(width) = value.trim().parse::<u16>() {
                self.action(Viewport(width.clamp(160, 8192)))
            } else {
                self.status = "Enter a width between 160 and 8192 px".into()
            }
            return;
        }
        let old = self.scene.current().p.clone();
        let p = self.scene.props();
        if f == Field::Binding {
            p.binding = value.trim().chars().take(1024).collect()
        } else if f == Field::Label {
            p.label = value.replace("\r\n", "\n").replace('\r', "\n");
            if p.kind == Text && p.label.contains('\n') && p.paragraph.is_none() {
                p.paragraph = Some(crate::typography::Paragraph::new(p.font))
            }
        } else if let Some(v) = value.parse::<f32>().ok().filter(|v| v.is_finite()) {
            let size = v.clamp(4., 32000.);
            match f {
                Field::Minimum if p.grid.is_some() => {
                    p.grid.as_mut().unwrap().minimum = v.round().clamp(32., 4096.) as u16
                }
                Field::Gap if p.grid.is_some() => {
                    p.grid.as_mut().unwrap().gap = v.round().clamp(0., 256.) as u16
                }
                Field::Padding if p.grid.is_some() => {
                    p.grid.as_mut().unwrap().padding = v.round().clamp(0., 128.) as u16
                }
                Field::X => p.r.x = v.clamp(-32000., 32000.),
                Field::Y => p.r.y = v.clamp(-32000., 32000.),
                Field::W => p.r.w = size,
                Field::H => p.r.h = size,
                Field::Radius => p.corners = [v.clamp(0., 10000.); 4],
                Field::Font if p.kind == Ink => {
                    p.font = v.clamp(1., 256.);
                    p.frame_ink()
                }
                Field::Leading => {
                    if let Some(a) = &mut p.paragraph {
                        a.leading = v.clamp(1., 4000.)
                    }
                }
                Field::Font => {
                    let size = v.clamp(2., 512.);
                    if let Some(a) = &mut p.paragraph {
                        a.leading = (a.leading * size / p.font).round().clamp(1., 4000.);
                    }
                    p.font = size;
                }
                _ => (),
            }
        }
        self.scene.changed(old);
        if self.scene.selected.is_empty()
            || matches!(f, Field::Minimum | Field::Gap | Field::Padding)
        {
            self.frame_viewport();
            self.reveal_grid_item()
        }
    }
    pub fn action(&mut self, cmd: Action) {
        self.finish(false);
        let path = self.scene.selected.clone();
        let root = path.is_empty();
        let before = self.scene.current().p.clone();
        if before.locked
            && !matches!(
                cmd,
                Code | Viewport(_)
                    | Source(_)
                    | Lock
                    | Pick(_)
                    | Board
                    | Parent
                    | Undo
                    | Redo
                    | Tool(_)
                    | Zoom(_)
                    | Fit
                    | Actual
                    | Tree(_)
                    | Collapse(_)
                    | Preview
                    | Focus
                    | Snap
            )
        {
            return;
        }
        if matches!(cmd, Undo | Redo | Remove | Cut | Arrange(_) | Hide) {
            self.unfocus();
            self.folded.clear()
        }
        self.hover = None;
        let was_grid = self.scene.root.p.grid.is_some();
        let revision = self.scene.revision;
        let fit_after = matches!(cmd, Layout(_) | Undo | Redo);
        match cmd {
            Viewport(width) => {
                self.scene.viewport = width;
                self.scene.layout();
                self.unfocus();
                self.frame_viewport()
            }
            Layout(on) if before.kind == Section && before.grid.is_some() != on => {
                self.scene.props().grid = on.then(crate::layout::Grid::default);
                self.scene.changed(before);
                self.mode = Mode::Resize;
                self.right_scroll = 0.;
            }
            Code => {
                self.code = !self.code;
                self.size(self.w, self.h)
            }
            Source(i) => {
                self.source = i;
                self.code_scroll = 0
            }
            Pick(p) => {
                self.pan = false;
                self.pen = false;
                self.select(p);
                self.reveal_grid_item()
            }
            Board => {
                self.unfocus();
                self.select(vec![])
            }
            Parent => {
                let mut p = path;
                p.pop();
                self.select(p)
            }
            Add(k) => self.insert(k, None),
            Pen => {
                self.pan = false;
                self.pen = !self.pen;
                self.status = "Drag to draw, then edit the curve with Points".into()
            }
            Tool(v) => {
                self.pen = false;
                self.pan = v
            }
            Snap => self.snap = !self.snap,
            Undo | Redo => {
                self.scene.step(cmd == Redo);
                self.mode = Mode::Resize
            }
            Preview => {
                self.preview = !self.preview;
                self.size(self.w, self.h)
            }
            Zoom(f) => self.zoom_at(
                self.zoom * f,
                (
                    self.area.x + self.area.w / 2.,
                    self.area.y + self.area.h / 2.,
                ),
            ),
            Fit => {
                self.unfocus();
                self.fit()
            }
            Actual => {
                self.zoom = 1.;
                self.center(self.scene.root.frame())
            }
            Focus if !root => {
                if self.focus.is_some() {
                    self.unfocus()
                } else {
                    let r = self.scene.root.world(&path);
                    self.focus = Some((path, self.origin, self.zoom));
                    self.zoom = ((self.area.w - 112.) / r.w)
                        .min((self.area.h - 112.) / r.h)
                        .clamp(0.05, 6.);
                    self.center(r)
                }
            }
            Copy | Cut if !root => {
                self.clipboard = Some(self.scene.current().clone());
                self.status = "Copied layer".into();
                if cmd == Cut {
                    self.scene.remove()
                }
            }
            Paste | Duplicate => {
                let copy = if cmd == Paste {
                    self.clipboard.clone()
                } else if !root {
                    Some(self.scene.current().clone())
                } else {
                    None
                };
                if let Some(mut c) = copy {
                    let parent = if cmd == Paste {
                        self.parent()
                    } else {
                        path[..path.len() - 1].to_vec()
                    };
                    if !c.valid(parent.len() + 1) || self.scene.root.count() + c.count() > 20001 {
                        self.status = "Layer limit reached".into();
                        return;
                    }
                    let r = self.scene.root.get(&parent).unwrap().p.r;
                    c.p.r.x = (c.p.r.x + 16.).min((r.w - c.p.r.w).max(0.));
                    c.p.r.y = (c.p.r.y + 16.).min((r.h - c.p.r.h).max(0.));
                    if c.p.kind == Section
                        && c.p.grid.is_none()
                        && self.scene.root.get(&parent).unwrap().p.grid.is_none()
                        && (c.p.r.w > r.w || c.p.r.h > r.h)
                    {
                        self.status = "Section too large. Enlarge the destination first.".into();
                        return;
                    }
                    self.scene.add(parent, c);
                    self.reveal_grid_item();
                    self.code_scroll = 0;
                    self.mode = Mode::Resize
                }
            }
            Remove => {
                self.scene.remove();
                self.mode = Mode::Resize
            }
            Arrange(dir) => {
                self.scene.arrange(dir);
                self.reveal_grid_item()
            }
            SetMode(mode) => {
                self.pen = false;
                self.pan = false;
                if mode == Mode::Round && (before.kind == Ellipse || !before.polygon.is_empty()) {
                    self.status =
                        "Corners need a rectangular outline. Use Points for this shape.".into();
                    return;
                }
                self.mode = mode
            }
            Tree(sections) => {
                self.sections = sections;
                self.layers_scroll = 0
            }
            Collapse(p) => {
                if let Some(i) = self.folded.iter().position(|v| *v == p) {
                    self.folded.remove(i);
                } else {
                    self.folded.push(p)
                }
            }
            _ => {
                let parent = if root {
                    self.scene.root.p.r
                } else {
                    self.scene.root.get(&path[..path.len() - 1]).unwrap().p.r
                };
                let p = self.scene.props();
                match cmd {
                    Smooth(curved) if p.kind == Ink => {
                        p.smooth(curved);
                        self.mode = Mode::Shape
                    }
                    Reset if p.kind != Ink => {
                        p.polygon.clear();
                        p.corners = [0.; 4];
                        self.mode = Mode::Resize
                    }
                    Align(i) if !root => match i {
                        0..=2 => p.r.x = (parent.w - p.r.w) * (i as f32) / 2.,
                        _ => p.r.y = (parent.h - p.r.h) * ((i - 3) as f32) / 2.,
                    },
                    Fill(v) => p.fill = v,
                    Bold => p.strong = !p.strong,
                    Wrap(on) if p.kind == Text => {
                        if !on && p.label.contains('\n') {
                            self.status = "Remove line breaks before switching to one line".into();
                            return;
                        }
                        p.paragraph = on.then(|| {
                            p.paragraph
                                .unwrap_or_else(|| crate::typography::Paragraph::new(p.font))
                        });
                    }
                    TextAlign(i) if i <= 2 => {
                        if let Some(a) = &mut p.paragraph {
                            a.align = i
                        }
                    }
                    ScaleGroup(on) if p.kind == Section => p.scale_group = on,
                    Border => p.border = !p.border,
                    Hide if !root => p.hidden = !p.hidden,
                    Lock if !root => p.locked = !p.locked,
                    _ => (),
                }
                self.scene.changed(before)
            }
        }
        if was_grid != self.scene.root.p.grid.is_some() {
            self.scene.viewport = 0;
            self.scene.layout();
            self.size(self.w, self.h)
        } else if revision != self.scene.revision && fit_after && self.focus.is_none() {
            self.frame_viewport();
            self.reveal_grid_item()
        }
    }
    pub fn escape(&mut self) {
        if self.dragging() {
            self.finish(true)
        } else if self.preview {
            self.action(Preview)
        } else if self.focus.is_some() {
            self.unfocus()
        } else if self.mode != Mode::Resize {
            self.mode = Mode::Resize
        } else {
            self.pan = false;
            self.pen = false;
            self.select(vec![])
        }
    }
}
fn points(p: &Props) -> &[Point] {
    if p.polygon.is_empty() {
        &[(0., 0.), (1., 0.), (1., 1.), (0., 1.)]
    } else {
        &p.polygon
    }
}

// Only damage intersecting a node is painted. Chrome and layer rows stay cached
// throughout a gesture. Children share the parent clip and coordinate system.
fn render_node(p: &mut Paint, n: &Node, base: Point, s: f32, dirty: Rect, rectangular: bool) {
    let v = &n.p;
    let r = n.frame().scale(s).at(base);
    let s = if matches!(v.kind, Box | Ellipse | Ink) || (v.scale_group && v.grid.is_none()) {
        s * n.frame().w / v.r.w
    } else {
        s
    };
    if v.hidden || !r.touches(dirty) {
        return;
    }
    if rectangular && v.kind == Box && !v.border && v.polygon.is_empty() {
        if let Some(fill) = v.fill {
            if p.tile(r, v.corners.map(|d| d * s), fill, dirty) {
                return;
            }
        }
    }
    if v.kind == Ink {
        p.ink(v, r, s);
        return;
    }
    p.shape(v, r, s);
    if v.paragraph.is_some() {
        p.paragraph(r, n, s, dirty);
        return;
    }
    let clip = if !n.children.is_empty() || !v.polygon.is_empty() {
        Some(p.push_clip())
    } else {
        None
    };
    match v.kind {
        Section => {
            for c in &n.children {
                let x = dirty.x.max(r.x);
                let y = dirty.y.max(r.y);
                let clipped = rect(
                    x,
                    y,
                    (dirty.x + dirty.w).min(r.x + r.w) - x,
                    (dirty.y + dirty.h).min(r.y + r.h) - y,
                );
                render_node(
                    p,
                    c,
                    r.pos(),
                    s,
                    clipped,
                    rectangular && v.corners == [0.; 4] && v.polygon.is_empty(),
                )
            }
        }
        Box | Ellipse => (),
        _ => {
            let label = if v.kind == Select {
                v.label.split('|').next().unwrap_or("")
            } else {
                &v.label
            };
            let pad = match v.kind {
                Input | Select => 12.,
                Check | Radio => 28.,
                _ => 0.,
            } * s;
            if matches!(v.kind, Check | Radio) {
                let q = rect(r.x + 3. * s, r.y + r.h / 2. - 8. * s, 16. * s, 16. * s);
                let d = if v.kind == Check { 2. } else { 8. };
                p.round(q, d * s, MUTED);
                p.round(q.pad(-s), d * s, WHITE)
            }
            p.text(
                rect(r.x + pad, r.y, r.w - pad, r.h),
                label,
                v.font * s,
                v.ink,
                v.strong,
                v.kind == Button,
            );
            if v.kind == Select {
                p.text(
                    rect(r.x + r.w - 30. * s, r.y, 28. * s, r.h),
                    "⌄",
                    18. * s,
                    INK,
                    false,
                    true,
                )
            }
        }
    }
    if let Some(state) = clip {
        p.pop(state)
    }
}
impl Studio {
    pub fn draw(&mut self, p: &mut Paint, damage: Option<Rect>) {
        let a = self.area;
        let dirty = damage.unwrap_or(a);
        p.clip(dirty);
        p.fill(dirty, SURFACE);
        let mut y = (dirty.y / 20.).floor() * 20. + 0.5;
        while y < dirty.y + dirty.h {
            let mut x = (dirty.x / 20.).floor() * 20. + 0.5;
            while x < dirty.x + dirty.w {
                p.fill(rect(x, y, 1., 1.), 0xc6d4cd);
                x += 20.
            }
            y += 20.
        }
        let board = self.project(self.scene.root.frame());
        p.stroke(board.pad(1.), 0xcad7d0);
        render_node(p, &self.scene.root, self.origin, self.zoom, dirty, true);
        if !self.preview {
            if let Some(target) = self.drag.as_ref().and_then(|d| d.reorder) {
                let mut path = self.scene.selected.clone();
                *path.last_mut().unwrap() = target;
                let r = self.project(self.scene.root.world(&path));
                p.stroke(r, GREEN);
                p.stroke(r.pad(2.), GREEN);
                p.round(rect(r.x, r.y, 76., 23.), 4., GREEN);
                p.text(
                    rect(r.x, r.y, 76., 23.),
                    "Move here",
                    12.,
                    WHITE,
                    true,
                    true,
                )
            }
            if let Some(path) = &self.hover {
                if self.scene.root.get(path).is_some() {
                    p.stroke(self.project(self.scene.root.world(path)), 0x6f87d7)
                }
            }
            if !self.scene.selected.is_empty() && !self.scene.current().p.hidden {
                let r = self.selection();
                p.stroke(r.pad(1.), BLUE);
                let grips = self.grips();
                if self.mode == Mode::Shape && self.scene.current().p.kind == Ink {
                    for c in self.scene.current().p.segments() {
                        let [a, b, c, d] = crate::curves::mapped(c, r);
                        p.line(a, b, 0xd46d4b);
                        p.line(c, d, 0xd46d4b)
                    }
                } else if self.mode == Mode::Shape && !grips.is_empty() {
                    for i in 0..grips.len() {
                        p.line(grips[i].0, grips[(i + 1) % grips.len()].0, BLUE)
                    }
                }
                for ((x, y), g) in grips {
                    if matches!(g, Grip::Control(..)) {
                        p.circle((x, y), 5., 0xe46336);
                        p.circle((x, y), 2., WHITE)
                    } else if matches!(g, Grip::Resize(_)) {
                        let q = rect(x - 4., y - 4., 9., 9.);
                        p.fill(q, WHITE);
                        p.stroke(q, BLUE)
                    } else {
                        p.circle((x, y), 6., BLUE);
                        p.circle(
                            (x, y),
                            if matches!(g, Grip::Middle(_)) { 4. } else { 2. },
                            WHITE,
                        )
                    }
                }
            }
        }
        for w in self.stroke.windows(2) {
            p.line(w[0], w[1], GREEN)
        }
        if damage.is_some() {
            return;
        }
        p.clip(rect(0., 0., self.w, self.h));
        self.buttons.clear();
        self.chrome(p);
        if self.code && !self.preview {
            self.draw_code(p, true)
        }
    }
    fn button(&mut self, p: &mut Paint, r: Rect, t: &str, cmd: Action, active: bool) {
        let top = r.y < 56.;
        let (bg, fg) = match (top, active) {
            (true, true) => (LIME, INK),
            (true, false) => (0x27483d, WHITE),
            (false, true) => (MINT, GREEN),
            _ => (0xf0f4f2, INK),
        };
        p.round(r, 6., bg);
        p.text(r, t, 12., fg, active, true);
        self.buttons.push((r, cmd))
    }
    fn row(&mut self, p: &mut Paint, q: Rect, items: &[(&str, Action, bool)]) {
        let w = (q.w + 5.) / items.len() as f32;
        for (i, (t, cmd, on)) in items.iter().enumerate() {
            self.button(
                p,
                rect(q.x + i as f32 * w, q.y, w - 5., q.h),
                t,
                cmd.clone(),
                *on,
            )
        }
    }
    pub fn draw_code(&mut self, p: &mut Paint, controls: bool) {
        let r = self.code_rect();
        if !self.code || r.h < 60. {
            return;
        }
        p.clip(r);
        if controls {
            p.fill(r, WHITE);
            let mut left = r.x + 9.;
            for (t, a, w, on) in [
                ("Selection", Source(0), 77., self.source == 0),
                ("Asset", Source(1), 54., self.source == 1),
                ("Full page", Source(2), 74., self.source == 2),
                ("Browser", Browser, 70., false),
                ("Copy", CopyCode, 50., false),
                ("Save", SaveCode, 49., false),
                ("×", Code, 28., false),
            ] {
                self.button(p, rect(left, r.y + 5., w, 27.), t, a, on);
                left += w + 4.
            }
            p.label(
                left + 10.,
                r.y + 6.,
                r.x + r.w - left - 20.,
                match self.source {
                    0 if self.scene.in_grid() => "Grid item",
                    0 => "Position included",
                    1 => "Portable component",
                    _ => "Complete document",
                },
                MUTED,
                false,
            )
        }
        let content = rect(r.x, r.y + 37., r.w, r.h - 37.);
        p.fill(content, 0x142d26);
        let code = if self.stroke.len() >= 2 {
            let a = self.scene.root.world(&self.parent());
            let scale = self.scene.root.local_scale(&self.parent());
            let points = self
                .stroke
                .iter()
                .map(|p| {
                    let q = self.board_point(*p);
                    ((q.0 - a.x) / scale, (q.1 - a.y) / scale)
                })
                .collect::<Vec<_>>();
            crate::curves::stroke(&points, self.zoom * scale)
                .map(|n| {
                    if self.source == 0 {
                        crate::formats::placed(&n)
                    } else if self.source == 2 {
                        let parent = self.parent();
                        let dest = self.scene.root.get_mut(&parent).unwrap();
                        dest.children.push(n);
                        let result = crate::formats::page(&self.scene.root);
                        self.scene.root.get_mut(&parent).unwrap().children.pop();
                        result
                    } else {
                        crate::formats::component(&n)
                    }
                })
                .unwrap_or_default()
        } else {
            self.output()
        };
        let columns = ((r.w - 61.) / 8.).max(16.) as usize;
        let rows = (content.h / 18.) as usize;
        let mut index = 0usize;
        let mut line_start = 0;
        for (number, line) in code.lines().enumerate() {
            if index >= self.code_scroll + rows {
                // Count offscreen lines without allocating individual wrapped strings.
                index += line.chars().count().div_ceil(columns);
                continue;
            }
            let mut chars = line.chars().peekable();
            while chars.peek().is_some() {
                let s: String = chars.by_ref().take(columns).collect();
                if index >= self.code_scroll && index < self.code_scroll + rows {
                    let y = content.y + 4. + (index - self.code_scroll) as f32 * 18.;
                    if index == line_start {
                        p.text(
                            rect(r.x + 5., y, 36., 18.),
                            &(number + 1).to_string(),
                            11.,
                            0x81ad9e,
                            false,
                            true,
                        )
                    }
                    let c = if s.trim_start().starts_with('<') {
                        0xbff0af
                    } else {
                        0xe2f3ea
                    };
                    p.code(rect(r.x + 45., y, r.w - 51., 18.), &s, c);
                }
                index += 1;
            }
            line_start = index;
        }
        self.code_lines = index.saturating_sub(rows).saturating_add(1);
        if self.code_scroll >= self.code_lines {
            self.code_scroll = self.code_lines - 1;
            self.draw_code(p, false)
        }
    }
    fn chrome(&mut self, p: &mut Paint) {
        let (w, h, a) = (self.w, self.h, self.area);
        p.fill(rect(0., 0., w, 56.), 0x132e26);
        p.round(rect(17., 18., 13., 21.), 6., 0x70c5a2);
        p.round(rect(31., 11., 13., 21.), 6., LIME);
        p.text(rect(51., 0., 98., 56.), "Fernfold", 19., WHITE, true, false);
        self.row(
            p,
            rect(155., 12., 246., 32.),
            &[
                ("New", New, false),
                ("Open", Open, false),
                ("Save", Save, false),
                ("Save as", SaveAs, false),
            ],
        );
        p.text(
            rect(410., 0., (w - 660.).max(0.), 56.),
            &self.title,
            14.,
            WHITE,
            true,
            true,
        );
        self.button(
            p,
            rect(w - 237., 12., 96., 32.),
            if self.preview { "Edit" } else { "Preview" },
            Preview,
            false,
        );
        self.button(
            p,
            rect(w - 130., 12., 115., 32.),
            "Export HTML",
            Export,
            true,
        );
        p.fill(rect(0., 56., w, 42.), WHITE);
        let mut x = 12.;
        for (t, cmd, on, width) in [
            ("Select", Tool(false), !self.pan && !self.pen, 56.),
            ("Pen", Pen, self.pen, 50.),
            ("Pan", Tool(true), self.pan, 52.),
            ("Snap", Snap, self.snap, 58.),
            ("Undo", Undo, false, 56.),
            ("Redo", Redo, false, 56.),
            ("Board", Board, self.scene.selected.is_empty(), 58.),
            ("Check", CheckPage, false, 52.),
            ("Code", Code, self.code, 49.),
            (
                if self.source != 2 && crate::formats::vector(self.scene.current()) {
                    "Copy SVG"
                } else {
                    "Copy HTML"
                },
                CopyCode,
                true,
                80.,
            ),
        ] {
            self.button(p, rect(x, 62., width, 29.), t, cmd, on);
            x += width + 5.
        }
        self.row(
            p,
            rect(w - 246., 62., 232., 29.),
            &[
                ("−", Zoom(0.8), false),
                (&format!("{}%", (self.zoom * 100.).round()), Fit, false),
                ("+", Zoom(1.25), false),
                ("Fit", Fit, false),
                ("1:1", Actual, false),
            ],
        );
        p.stroke(rect(-1., 56., w + 2., 42.), LINE);
        if let Some(grid) = self.scene.root.p.grid {
            let board = self.scene.root.frame();
            let count = self
                .scene
                .root
                .children
                .iter()
                .filter(|c| !c.p.hidden)
                .count();
            let cols = grid.columns(board.w, count);
            p.fill(rect(a.x, 98., a.w, 40.), WHITE);
            let choice = self.scene.viewport;
            let width = if a.w > 590. { 266. } else { 211. };
            self.row(
                p,
                rect(a.x + 10., 103., width, 29.),
                &[
                    ("Desktop", Viewport(0), choice == 0),
                    ("Tablet", Viewport(768), choice == 768),
                    ("Phone", Viewport(390), choice == 390),
                ],
            );
            let size = self.field(Field::ViewWidth);
            self.button(
                p,
                rect(a.x + width + 20., 103., 82., 29.),
                &format!("{size} px"),
                Edit(Field::ViewWidth),
                !matches!(choice, 0 | 768 | 390),
            );
            let info = if a.w < 590. {
                format!("{cols} col")
            } else {
                format!(
                    "{:.0} × {:.0}   /   {} {}",
                    board.w,
                    board.h,
                    cols,
                    if cols == 1 { "column" } else { "columns" }
                )
            };
            p.label(
                a.x + width + 112.,
                105.,
                a.w - width - 120.,
                &info,
                MUTED,
                false,
            );
            p.line((a.x, 137.), (a.x + a.w, 137.), LINE);
        }
        if !self.preview {
            p.fill(rect(0., 98., a.x, h - 98.), WHITE);
            p.fill(rect(a.x + a.w, 98., w - a.w - a.x, h - 98.), WHITE);
            self.navigator(p);
            self.inspector(p)
        }
        p.clip(rect(0., 0., w, h));
        p.fill(rect(0., h - 32., w, 32.), 0xf8fbf9);
        p.line((0., h - 32.), (w, h - 32.), LINE);
        p.label(13., h - 29., w * 0.4, &self.status, GREEN, true);
        p.text(rect(w*0.4,h-32.,w*0.6-15.,32.),"Space + drag to pan     •     Ctrl + wheel to zoom     •     Shift to constrain     •     Esc to exit",12.,MUTED,false,true)
    }
    fn navigator(&mut self, p: &mut Paint) {
        let w = self.area.x;
        let h = self.h;
        self.row(
            p,
            rect(12., 111., w - 24., 33.),
            &[
                ("Layers", Tree(false), !self.sections),
                ("Sections", Tree(true), self.sections),
            ],
        );
        p.label(
            13.,
            150.,
            w - 25.,
            if self.scene.root.p.grid.is_some() {
                "Grid items in reading order"
            } else {
                "Front first within free groups"
            },
            MUTED,
            false,
        );
        let library = h - 230.;
        let mut row = 0;
        let mut path = vec![];
        struct Tree<'a> {
            rows: &'a mut Vec<(Rect, Action)>,
            sections: bool,
            folded: &'a [Path],
            sel: &'a [usize],
            w: f32,
            scroll: i32,
            limit: f32,
        }
        fn visit(t: &mut Tree, p: &mut Paint, n: &Node, path: &mut Path, row: &mut i32) {
            for slot in 0..n.children.len() {
                let i = if n.p.grid.is_some() {
                    slot
                } else {
                    n.children.len() - 1 - slot
                };
                let child = &n.children[i];
                let v = &child.p;
                if t.sections && v.kind != Section {
                    continue;
                }
                path.push(i);
                let y = 179. + (*row - t.scroll) as f32 * 30.;
                *row += 1;
                let collapsed = t.folded.contains(path);
                if y >= 179. && y + 29. < t.limit {
                    let r = rect(9., y, t.w - 18., 28.);
                    let active = path == t.sel;
                    if active {
                        p.round(r, 5., MINT)
                    }
                    let x = 11. + (path.len().min(5) - 1) as f32 * 11.;
                    let symbol = if v.locked {
                        "◆"
                    } else if v.hidden {
                        "–"
                    } else if v.kind == Section {
                        if collapsed {
                            "▸"
                        } else {
                            "▾"
                        }
                    } else if v.kind == Text {
                        "T"
                    } else {
                        "□"
                    };
                    p.text(rect(x, y, 22., 28.), symbol, 13., GREEN, true, true);
                    p.label(
                        x + 24.,
                        y + 1.,
                        t.w - x - 38.,
                        if v.label.is_empty() {
                            v.kind.label()
                        } else {
                            &v.label
                        },
                        if active {
                            GREEN
                        } else if v.hidden {
                            MUTED
                        } else {
                            INK
                        },
                        active,
                    );
                    t.rows.push((r, Pick(path.clone())));
                    if !child.children.is_empty() {
                        t.rows.push((rect(x, y, 22., 28.), Collapse(path.clone())))
                    }
                }
                if !collapsed && !v.locked && !v.hidden {
                    visit(t, p, child, path, row)
                }
                path.pop();
            }
        }
        let mut t = Tree {
            rows: &mut self.buttons,
            sections: self.sections,
            folded: &self.folded,
            sel: &self.scene.selected,
            w,
            scroll: self.layers_scroll,
            limit: library,
        };
        visit(&mut t, p, &self.scene.root, &mut path, &mut row);
        self.layer_count = row;
        if self.layers_scroll >= row && self.layers_scroll != 0 {
            self.layers_scroll = 0;
            self.navigator(p);
            return;
        }
        if row == 0 {
            p.label(14., 188., w - 28., "Add a section below", MUTED, false)
        }
        p.line((12., library), (w - 12., library), LINE);
        p.label(12., library + 7., w - 24., "Insert", INK, true);
        let parent = self.scene.root.get(&self.parent()).unwrap();
        p.label(
            12.,
            library + 32.,
            w - 24.,
            &format!("Into {}", parent.p.label),
            GREEN,
            false,
        );
        for (i, k) in TYPES.iter().enumerate() {
            let width = (w - 19.) / 3.;
            self.button(
                p,
                rect(
                    12. + (i % 3) as f32 * width,
                    library + 64. + (i / 3) as f32 * 41.,
                    width - 5.,
                    36.,
                ),
                k.label(),
                Add(*k),
                false,
            )
        }
    }
    fn inspector(&mut self, p: &mut Paint) {
        let x = self.area.x + self.area.w;
        let w = self.w - x;
        let root = self.scene.selected.is_empty();
        let v = self.scene.current().p.clone();
        p.clip(rect(x, 98., w, self.h - 130.));
        let start = self.buttons.len();
        let managed = self.scene.in_grid();
        let mut y = 112. - self.right_scroll;
        let left = x + 14.;
        let width = w - 28.;
        let span = |y| rect(left, y, width, 31.);
        p.text(
            span(y),
            if root { "Board" } else { v.kind.label() },
            17.,
            INK,
            true,
            false,
        );
        if !root {
            self.button(
                p,
                rect(x + w - 91., y, 76., 29.),
                if self.focus.is_some() {
                    "Exit focus"
                } else {
                    "Focus"
                },
                Focus,
                self.focus.is_some(),
            )
        }
        y += 40.;
        let field = |p: &mut Paint, ui: &mut Self, r: Rect, f: Field, title: &str| {
            p.round(r, 5., 0xf2f5f3);
            let pad = if title.is_empty() { 8. } else { 28. };
            if !title.is_empty() {
                p.label(r.x + 6., r.y + 2., 23., title, MUTED, false)
            }
            p.label(
                r.x + pad,
                r.y + 2.,
                r.w - pad - 4.,
                &ui.field(f),
                INK,
                false,
            );
            ui.buttons.push((r, Edit(f)))
        };
        field(p, self, span(y), Field::Label, "");
        y += 42.;
        if v.kind == Text {
            self.row(
                p,
                rect(left, y, width * 0.64, 31.),
                &[("Color", Color(true), false), ("Bold", Bold, v.strong)],
            );
            field(
                p,
                self,
                rect(left + width * 0.66, y, width * 0.34, 31.),
                Field::Font,
                "px",
            );
            y += 36.;
            p.text(
                span(y),
                "Shift + Enter adds a line",
                12.,
                MUTED,
                false,
                false,
            );
            y += 32.;
            self.row(
                p,
                span(y),
                &[
                    ("One line", Wrap(false), v.paragraph.is_none()),
                    ("Wrap text", Wrap(true), v.paragraph.is_some()),
                ],
            );
            y += 36.;
            if let Some(a) = v.paragraph {
                self.row(
                    p,
                    span(y),
                    &[
                        ("Left", TextAlign(0), a.align == 0),
                        ("Center", TextAlign(1), a.align == 1),
                        ("Right", TextAlign(2), a.align == 2),
                    ],
                );
                y += 36.;
                p.label(left, y + 2., width * 0.55, "Line height", MUTED, false);
                field(
                    p,
                    self,
                    rect(left + width * 0.56, y, width * 0.44, 31.),
                    Field::Leading,
                    "px",
                );
                y += 38.;
            }
        }
        if v.kind == Section {
            p.label(left, y, width, "Layout", INK, true);
            y += 29.;
            self.row(
                p,
                span(y),
                &[
                    ("Free", Layout(false), v.grid.is_none()),
                    ("Auto grid", Layout(true), v.grid.is_some()),
                ],
            );
            y += 38.;
            if let Some(grid) = v.grid {
                for (title, f) in [
                    ("Min column", Field::Minimum),
                    ("Gap", Field::Gap),
                    ("Padding", Field::Padding),
                ] {
                    p.label(left, y + 2., width * 0.55, title, MUTED, false);
                    field(
                        p,
                        self,
                        rect(left + width * 0.56, y, width * 0.44, 31.),
                        f,
                        "px",
                    );
                    y += 36.;
                }
                let node = self.scene.current();
                let total = node.children.iter().filter(|c| !c.p.hidden).count();
                let columns = grid.columns(node.frame().w, total);
                let msg = format!(
                    "{} visible  /  {} {}  /  {:.0} px high",
                    total,
                    columns,
                    if columns == 1 { "col" } else { "cols" },
                    node.frame().h
                );
                p.text(span(y), &msg, 12., GREEN, false, false);
                y += 34.;
            } else if managed {
                self.row(
                    p,
                    span(y),
                    &[
                        ("Fixed content", ScaleGroup(false), !v.scale_group),
                        ("Scale to fit", ScaleGroup(true), v.scale_group),
                    ],
                );
                y += 38.;
            } else if root {
                p.text(
                    span(y),
                    "Auto grid reflows items to fit the screen.",
                    12.,
                    MUTED,
                    false,
                    false,
                );
                y += 34.;
            }
        }
        if matches!(v.kind, Button | Input | Radio | Check | Select) {
            p.label(
                left,
                y,
                width,
                if v.kind == Button {
                    "Link  /  #target or https://"
                } else {
                    "Form field name"
                },
                MUTED,
                false,
            );
            y += 27.;
            field(p, self, span(y), Field::Binding, "");
            y += 38.
        }
        if !root {
            self.row(
                p,
                span(y),
                &[
                    ("Parent", Parent, false),
                    ("Copy", Copy, false),
                    ("Paste", Paste, false),
                ],
            );
            y += 36.;
            self.row(
                p,
                span(y),
                &[("Duplicate", Duplicate, false), ("Delete", Remove, false)],
            );
            y += 42.;
        }
        p.label(
            left,
            y,
            width,
            if managed {
                "Grid item"
            } else if root && v.grid.is_some() {
                "Maximum page width"
            } else if root {
                "Dimensions"
            } else {
                "Position & size"
            },
            INK,
            true,
        );
        y += 31.;
        let half = (width - 6.) / 2.;
        if !root && !managed {
            field(p, self, rect(left, y, half, 31.), Field::X, "X");
            field(p, self, rect(left + half + 6., y, half, 31.), Field::Y, "Y");
            y += 37.
        }
        if managed {
            let r = self.scene.current().frame();
            p.text(
                span(y),
                &format!("{:.1} × {:.1} px   /   Drag to reorder", r.w, r.h),
                12.,
                GREEN,
                false,
                false,
            );
            y += 32.;
            self.row(
                p,
                span(y),
                &[
                    ("Earlier", Arrange(-1), false),
                    ("Later", Arrange(1), false),
                ],
            );
            y += 37.;
            if v.grid.is_none() && !crate::formats::vector(self.scene.current()) {
                if v.scale_group {
                    p.label(left, y + 1., half, "Base width", MUTED, false);
                    field(
                        p,
                        self,
                        rect(left + half + 6., y, half, 31.),
                        Field::W,
                        "px",
                    );
                    y += 38.;
                }
                p.label(
                    left,
                    y + 1.,
                    half,
                    if v.paragraph.is_some() {
                        "Min height"
                    } else {
                        "Height"
                    },
                    MUTED,
                    false,
                );
                field(
                    p,
                    self,
                    rect(left + half + 6., y, half, 31.),
                    Field::H,
                    "px",
                );
                y += 38.;
            }
        } else {
            field(p, self, rect(left, y, half, 31.), Field::W, "W");
            if v.grid.is_none() {
                field(p, self, rect(left + half + 6., y, half, 31.), Field::H, "H");
            } else {
                p.label(
                    left + half + 10.,
                    y + 2.,
                    half - 6.,
                    "Auto height",
                    MUTED,
                    false,
                );
            }
            y += 43.;
        }
        if v.kind == Ink {
            p.label(left, y, width, "Vector path", INK, true);
            y += 30.;
            self.row(
                p,
                span(y),
                &[
                    (
                        if managed { "Order" } else { "Resize" },
                        SetMode(Mode::Resize),
                        self.mode == Mode::Resize,
                    ),
                    ("Points", SetMode(Mode::Shape), self.mode == Mode::Shape),
                ],
            );
            y += 37.;
            self.row(
                p,
                span(y),
                &[
                    ("Smooth", Smooth(true), false),
                    ("Straight", Smooth(false), false),
                ],
            );
            y += 37.;
            p.label(
                left,
                y,
                width,
                "Orange handles control the bend",
                MUTED,
                false,
            );
            y += 30.;
        } else if !root {
            p.label(left, y, width, "Shape", INK, true);
            y += 30.;
            self.row(
                p,
                span(y),
                &[
                    (
                        if managed { "Order" } else { "Resize" },
                        SetMode(Mode::Resize),
                        self.mode == Mode::Resize,
                    ),
                    ("Corners", SetMode(Mode::Round), self.mode == Mode::Round),
                    ("Points", SetMode(Mode::Shape), self.mode == Mode::Shape),
                ],
            );
            y += 38.;
            field(p, self, rect(left, y, half, 31.), Field::Radius, "R");
            self.button(
                p,
                rect(left + half + 6., y, half, 31.),
                "Reset shape",
                Reset,
                false,
            );
            y += 42.;
        }
        p.label(left, y, width, "Appearance", INK, true);
        y += 32.;
        for (i, &c) in PALETTE.iter().enumerate() {
            let d = width / 10.;
            let center = (left + (i as f32 + 0.5) * d, y + 10.);
            p.circle(
                center,
                d * 0.46,
                if v.fill == Some(c) { BLUE } else { LINE },
            );
            p.circle(center, d * 0.37, c);
            self.buttons
                .push((rect(center.0 - d / 2., y, d, 23.), Fill(Some(c))))
        }
        y += 31.;
        self.row(
            p,
            span(y),
            &[
                ("Fill", Color(false), false),
                ("Clear fill", Fill(None), v.fill.is_none()),
                (
                    if v.kind == Ink { "Stroke" } else { "Outline" },
                    if v.kind == Ink { Color(true) } else { Border },
                    v.border,
                ),
            ],
        );
        y += 39.;
        if root {
            self.button(p, span(y), "Paste on board", Paste, false);
            y += 52.;
            self.button(p, span(y), "New responsive example", NewGrid, true);
            y += 40.;
            p.label(left, y, width, "Native design surface", INK, true);
            for (i, t) in [
                "Drag an insert tool onto the board.",
                "Double-click a layer to edit text.",
                "Pen draws an editable SVG path.",
                "Ctrl-click to select underneath.",
                "Ctrl + D duplicates a layer.",
                "Scroll this panel for more controls.",
            ]
            .iter()
            .enumerate()
            {
                p.text(span(y + 32. + i as f32 * 25.), t, 12., MUTED, false, false)
            }
        } else {
            if v.kind == Ink {
                p.label(left, y, width * 0.6, "Stroke width", INK, true);
            } else if matches!(v.kind, Button | Input | Select | Check | Radio) {
                self.row(
                    p,
                    rect(left, y, width * 0.64, 31.),
                    &[("Text", Color(true), false), ("Bold", Bold, v.strong)],
                );
            }
            if matches!(v.kind, Button | Input | Select | Check | Radio | Ink) {
                field(
                    p,
                    self,
                    rect(left + width * 0.66, y, width * 0.34, 31.),
                    Field::Font,
                    "px",
                );
            } else {
                y -= 34.
            }
            y += 42.;
            if !managed {
                p.label(left, y, width, "Arrange", INK, true);
                y += 30.;
                self.row(
                    p,
                    span(y),
                    &[
                        ("To front", Arrange(100000), false),
                        ("To back", Arrange(-100000), false),
                    ],
                );
                y += 36.;
                self.row(
                    p,
                    span(y),
                    &[
                        ("Forward", Arrange(1), false),
                        ("Backward", Arrange(-1), false),
                    ],
                );
                y += 36.;
                self.row(
                    p,
                    span(y),
                    &[
                        ("Left", Align(0), false),
                        ("Center", Align(1), false),
                        ("Right", Align(2), false),
                    ],
                );
                y += 36.;
                self.row(
                    p,
                    span(y),
                    &[
                        ("Top", Align(3), false),
                        ("Middle", Align(4), false),
                        ("Bottom", Align(5), false),
                    ],
                );
                y += 36.;
            }
            self.row(
                p,
                span(y),
                &[
                    (if v.locked { "Unlock" } else { "Lock" }, Lock, v.locked),
                    (if v.hidden { "Show" } else { "Hide" }, Hide, v.hidden),
                ],
            )
        }
        self.scroll_limit =
            (y + self.right_scroll + if root { 215. } else { 86. } - self.h).max(0.);
        let mut i = 0;
        self.buttons.retain(|(r, _)| {
            i += 1;
            i <= start || r.y >= 98. && r.y + r.h <= self.h - 32.
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scaled_free_drag_and_pen_use_design_coordinates() {
        let mut board = blank();
        board.p.grid = Some(crate::layout::Grid::default());
        let mut group = Node::new(Section, rect(0., 0., 700., 400.), "Group");
        group.p.scale_group = true;
        let mut panel = Node::new(Section, rect(30., 40., 600., 300.), "Panel");
        panel
            .children
            .push(Node::new(Button, rect(40., 60., 200., 72.), "Go"));
        group.children.push(panel);
        board.children.push(group);
        let mut u = Studio::new(board);
        u.action(Viewport(390));
        assert_eq!(u.zoom, 1.);
        let r = u.scene.root.world(&[0, 0, 0]);
        assert_eq!(r, rect(55., 70., 100., 36.));
        let point = u.project(r);
        let press = (point.x + 25., point.y + 14.);
        let rev = u.scene.revision;
        let origin = u.origin;
        for i in 0..100 {
            u.moving((press.0 + i as f32 % 30., press.1), false);
        }
        u.down(press, false, false);
        u.finish(false);
        assert_eq!(u.scene.selected, [0, 0, 0]);
        assert_eq!(u.origin, origin);
        assert_eq!(u.scene.revision, rev);
        u.down(press, false, false);
        u.moving((press.0 + 28., press.1 + 10.), false);
        u.finish(false);
        assert_eq!(u.scene.current().p.r.pos(), (96., 80.));
        assert_eq!(u.selection(), point.at((28., 10.)));
        u.action(Undo);
        assert_eq!(u.scene.root.world(&[0, 0, 0]), r);
        u.action(Pick(vec![0, 0]));
        let panel = u.selection();
        u.action(Pen);
        u.down((panel.x + 20., panel.y + 110.), false, false);
        u.moving((panel.x + 70., panel.y + 120.), false);
        u.moving((panel.x + 200., panel.y + 100.), false);
        u.finish(false);
        assert_eq!(u.scene.current().p.kind, Ink);
        assert!(u.scene.current().p.r.w >= 360.);
        assert!((u.selection().x - panel.x - 20.).abs() < 4.);
        u.action(Undo);
        assert_eq!(u.scene.root.count(), 4);
    }
    #[test]
    fn paragraph_edit_preserves_explicit_breaks_and_undo() {
        let mut u = Studio::new(blank());
        u.action(Add(Text));
        u.update(Field::W, "120".into());
        u.update(Field::Label, "First\r\n\r\nLast\n".into());
        assert_eq!(u.scene.current().lines.rows, ["First", "", "Last"]);
        let code = u.output();
        u.action(Wrap(false));
        assert_eq!(code, u.output());
        u.action(TextAlign(1));
        assert!(u.output().contains("text-align:center"));
        u.action(Undo);
        assert_eq!(code, u.output());
        u.update(Field::Label, "abcdefghijklmnopqrstu".into());
        assert!(u.scene.current().lines.rows.len() > 1);
        u.action(Wrap(false));
        assert!(u.scene.current().p.paragraph.is_none());
        u.action(Undo);
        assert!(u.scene.current().lines.rows.len() > 1);
    }
    #[test]
    fn grid_drag_and_preview() {
        let mut u = Studio::new(blank());
        u.action(Add(Button));
        u.update(Field::Label, "First".into());
        u.action(Add(Input));
        u.action(Board);
        let before = u.scene.root.clone();
        u.action(Layout(true));
        let rev = u.scene.revision;
        for w in [768, 390, 0] {
            u.action(Viewport(w));
            assert_eq!(u.scene.revision, rev)
        }
        let start = u.project(u.scene.root.world(&[0]));
        let end = u.project(u.scene.root.world(&[1]));
        let press = (start.x + 12., start.y + 12.);
        let drop = (end.x + 15., end.y + 12.);
        u.down(press, false, false);
        u.moving(drop, false);
        u.finish(true);
        assert_eq!(u.scene.revision, rev);
        u.down(press, false, false);
        u.moving(drop, false);
        u.finish(false);
        assert_eq!(u.scene.selected, [1]);
        assert_eq!(u.scene.current().p.label, "First");
        u.action(Undo);
        u.action(Undo);
        assert_eq!(u.scene.root, before);
        assert_eq!(u.scene.root.frame(), before.p.r);
        u.action(Redo);
        assert!(u.scene.root.p.grid.is_some());
        u.action(Pick(vec![0]));
        assert!(crate::formats::page(&u.scene.root).contains(&u.output()));
    }
    #[test]
    fn selection_code_and_keyboard() {
        let mut u = Studio::new(blank());
        u.action(Add(Box));
        let start = u.output();
        assert!(start.contains("<svg"));
        u.nudge(5., 6.);
        assert_ne!(start, u.output());
        assert!(crate::formats::page(&u.scene.root).contains(&u.output()));
        u.action(Source(1));
        let asset = u.output();
        assert!(!asset.contains("position:absolute"));
        u.nudge(10., 20.);
        assert_eq!(asset, u.output());
        u.action(Source(2));
        assert_eq!(u.output(), crate::formats::page(&u.scene.root));
        u.action(Hide);
        assert!(!u.output().contains("<svg"));
        u.action(Undo);
        assert!(u.output().contains("<svg"));
        u.action(Lock);
        let pos = u.selection();
        u.nudge(40., 10.);
        assert_eq!(pos, u.selection());
    }
    #[test]
    fn shape_and_cancel() {
        let mut u = Studio::new(blank());
        u.action(Add(Box));
        u.action(SetMode(Mode::Round));
        let first = u.grips()[0].0;
        let r = u.selection();
        u.down(first, false, false);
        u.moving((first.0 + 12., first.1 + 12.), false);
        u.finish(false);
        assert_eq!(r, u.selection());
        let radii = u.scene.current().p.corners;
        assert!(radii[0] > radii[1]);
        u.action(Undo);
        assert_eq!(u.scene.current().p.corners, [18.; 4]);
        u.action(Pen);
        u.down((400., 250.), false, false);
        u.moving((560., 290.), false);
        u.escape();
        assert_eq!(u.scene.root.count(), 2);
    }
    #[test]
    fn edit_and_cancel() {
        let mut u = Studio::new(blank());
        u.action(Add(Section));
        u.action(Add(Button));
        u.action(Copy);
        u.action(Board);
        u.action(Add(Section));
        u.action(Paste);
        assert_eq!(u.scene.selected, [1, 0]);
        let r = u.selection();
        let center = (r.x + r.w / 2., r.y + r.h / 2.);
        let revision = u.scene.revision;
        u.down(center, false, false);
        u.moving((center.0 + 1., center.1), false);
        u.finish(false);
        assert_eq!(revision, u.scene.revision);
        u.down(center, false, false);
        u.moving((center.0 + 50., center.1), false);
        u.finish(true);
        assert_eq!(u.selection(), r);
        u.action(SetMode(Mode::Shape));
        u.down(r.edge(1), false, false);
        u.moving((center.0, center.1), false);
        u.finish(false);
        assert_eq!(u.scene.current().p.polygon.len(), 5);
        u.action(Undo);
        assert!(u.scene.current().p.polygon.is_empty())
    }
}
