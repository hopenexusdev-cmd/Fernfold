use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
pub type Path = Vec<usize>;
pub type Point = (f32, f32);

#[derive(Default, Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}
impl Rect {
    pub fn pos(self) -> Point {
        (self.x, self.y)
    }
    pub fn at(self, (x, y): Point) -> Self {
        rect(self.x + x, self.y + y, self.w, self.h)
    }
    pub fn scale(self, s: f32) -> Self {
        rect(self.x * s, self.y * s, self.w * s, self.h * s)
    }
    pub fn pad(self, d: f32) -> Self {
        rect(self.x - d, self.y - d, self.w + 2. * d, self.h + 2. * d)
    }
    pub fn contains(self, (x, y): Point) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
    pub fn touches(self, b: Self) -> bool {
        self.x < b.x + b.w && self.y < b.y + b.h && self.x + self.w > b.x && self.y + self.h > b.y
    }
    pub fn union(self, b: Self) -> Self {
        let x = self.x.min(b.x);
        let y = self.y.min(b.y);
        rect(
            x,
            y,
            (self.x + self.w).max(b.x + b.w) - x,
            (self.y + self.h).max(b.y + b.h) - y,
        )
    }
    pub fn edge(self, i: usize) -> Point {
        let a = [
            (0., 0.),
            (0.5, 0.),
            (1., 0.),
            (1., 0.5),
            (1., 1.),
            (0.5, 1.),
            (0., 1.),
            (0., 0.5),
        ][i];
        (self.x + self.w * a.0, self.y + self.h * a.1)
    }
    pub fn resize(&mut self, edge: usize, x: f32, y: f32) {
        if matches!(edge, 0 | 6 | 7) {
            let d = x.min(self.w - 4.);
            self.x += d;
            self.w -= d
        }
        if matches!(edge, 2..=4) {
            self.w = (self.w + x).max(4.)
        }
        if edge <= 2 {
            let d = y.min(self.h - 4.);
            self.y += d;
            self.h -= d
        }
        if matches!(edge, 4..=6) {
            self.h = (self.h + y).max(4.)
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Ink,
    Section,
    Text,
    Box,
    Ellipse,
    Button,
    Input,
    Check,
    Radio,
    Select,
}
use Kind::*;
pub const TYPES: [Kind; 9] = [
    Section, Text, Box, Ellipse, Button, Input, Check, Radio, Select,
];
impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Ink => "Drawing",
            Section => "Section",
            Text => "Text",
            Box => "Box",
            Ellipse => "Ellipse",
            Button => "Button",
            Input => "Input",
            Check => "Checkbox",
            Radio => "Radio",
            Select => "Select",
        }
    }
}
pub const WHITE: u32 = 0xffffff;
pub const INK: u32 = 0x193b32;
pub const GREEN: u32 = 0x167858;
pub const PALETTE: [u32; 10] = [
    WHITE, 0xe9f2ec, 0xb8df95, 0x65c5a3, GREEN, INK, 0x323450, 0x655ae4, 0xfa835f, 0xffd18b,
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Props {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grid: Option<crate::layout::Grid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paragraph: Option<crate::typography::Paragraph>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub scale_group: bool,
    pub kind: Kind,
    pub r: Rect,
    pub label: String,
    #[serde(default)]
    pub binding: String,
    pub fill: Option<u32>,
    pub ink: u32,
    pub font: f32,
    pub strong: bool,
    pub corners: [f32; 4],
    pub polygon: Vec<Point>,
    #[serde(default)]
    pub controls: Vec<[Point; 2]>,
    pub hidden: bool,
    pub locked: bool,
    pub border: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Node {
    #[serde(skip)]
    pub(crate) resolved: Option<Rect>,
    #[serde(skip)]
    pub lines: crate::typography::Lines,
    pub p: Props,
    pub children: Vec<Node>,
}
impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.p == other.p && self.children == other.children
    }
}
impl Node {
    pub fn new(kind: Kind, r: Rect, label: &str) -> Self {
        let fill = match kind {
            Section | Input | Select => Some(WHITE),
            Box => Some(0xb8df95),
            Ellipse => Some(0xfa835f),
            Button => Some(GREEN),
            _ => None,
        };
        let ink = if kind == Button { WHITE } else { INK };
        let radius = if matches!(kind, Box | Section) {
            18.
        } else {
            8.
        };
        Self {
            resolved: None,
            lines: Default::default(),
            p: Props {
                grid: None,
                paragraph: None,
                scale_group: false,
                kind,
                r,
                label: label.into(),
                binding: String::new(),
                fill,
                ink,
                font: if kind == Text { 22. } else { 16. },
                strong: kind == Button,
                corners: [radius; 4],
                polygon: vec![],
                controls: vec![],
                hidden: false,
                locked: false,
                border: matches!(kind, Section | Input | Select),
            },
            children: vec![],
        }
    }
    pub fn get(&self, path: &[usize]) -> Option<&Self> {
        path.iter().try_fold(self, |n, &i| n.children.get(i))
    }
    pub fn get_mut(&mut self, path: &[usize]) -> Option<&mut Self> {
        path.iter().try_fold(self, |n, &i| n.children.get_mut(i))
    }
    pub fn world(&self, path: &[usize]) -> Rect {
        let mut current = self;
        let mut r = self.frame();
        let mut scale = 1.;
        for &i in path {
            scale *= current.content_scale();
            current = &current.children[i];
            r = current.frame().scale(scale).at(r.pos())
        }
        r
    }
    pub fn hit(&self, point: Point, skip: &mut usize) -> Option<Path> {
        fn find(n: &Node, pt: Point, trail: &mut Path, skip: &mut usize) -> bool {
            for (i, c) in n.children.iter().enumerate().rev() {
                let r = c.frame();
                if c.p.hidden || c.p.locked || !r.contains(pt) {
                    continue;
                }
                let mapped = (
                    c.p.r.x + (pt.0 - r.x) * c.p.r.w / r.w,
                    c.p.r.y + (pt.1 - r.y) * c.p.r.h / r.h,
                );
                if !c.p.contains(mapped) {
                    continue;
                }
                trail.push(i);
                let scale = c.content_scale();
                if find(c, ((pt.0 - r.x) / scale, (pt.1 - r.y) / scale), trail, skip) {
                    return true;
                }
                if *skip == 0 {
                    return true;
                }
                *skip -= 1;
                trail.pop();
            }
            false
        }
        let mut path = vec![];
        find(self, point, &mut path, skip).then_some(path)
    }
    pub fn count(&self) -> usize {
        1 + self.children.iter().map(Node::count).sum::<usize>()
    }
    pub fn valid(&self, depth: usize) -> bool {
        let r = self.p.r;
        depth <= 32
            && (!self.p.scale_group || self.p.kind == Section)
            && self.p.paragraph.is_none_or(|v| {
                self.p.kind == Text && v.align <= 2 && (1.0..=4000.).contains(&v.leading)
            })
            && self
                .p
                .grid
                .is_none_or(|g| self.p.kind == Section && g.valid())
            && r.x.is_finite()
            && r.y.is_finite()
            && r.x.abs() < 1e6
            && r.y.abs() < 1e6
            && (1.0..=100000.).contains(&r.w)
            && (1.0..=100000.).contains(&r.h)
            && self.p.label.len() <= 65536
            && self.p.binding.len() <= 4096
            && (self.p.kind != Ink
                || (self.p.polygon.len() >= 2 && self.p.controls.len() + 1 == self.p.polygon.len()))
            && self
                .p
                .controls
                .iter()
                .flatten()
                .all(|(x, y)| (0.0..=1.).contains(x) && (0.0..=1.).contains(y))
            && (1.0..=1000.).contains(&self.p.font)
            && self.p.corners.iter().all(|v| (0.0..=100000.).contains(v))
            && (self.p.polygon.is_empty()
                || ((if self.p.kind == Ink { 2 } else { 3 })..=4096)
                    .contains(&self.p.polygon.len()))
            && self
                .p
                .polygon
                .iter()
                .all(|&(x, y)| (0.0..=1.).contains(&x) && (0.0..=1.).contains(&y))
            && (self.children.is_empty() || self.p.kind == Section)
            && self.children.iter().all(|c| c.valid(depth + 1))
    }
}
impl Props {
    pub fn contains(&self, pt: Point) -> bool {
        if !self.r.contains(pt) {
            return false;
        }
        let x = (pt.0 - self.r.x) / self.r.w;
        let y = (pt.1 - self.r.y) / self.r.h;
        if self.kind == Ink {
            return self.hits_ink(pt);
        }
        if !self.polygon.is_empty() {
            let mut inside = false;
            let mut prev = self.polygon[self.polygon.len() - 1];
            for &(u, v) in &self.polygon {
                if (v > y) != (prev.1 > y) && x < (prev.0 - u) * (y - v) / (prev.1 - v) + u {
                    inside = !inside
                }
                prev = (u, v)
            }
            return inside;
        }
        if self.kind == Ellipse {
            return (x - 0.5).powi(2) + (y - 0.5).powi(2) <= 0.25;
        }
        true
    }
}
pub fn blank() -> Node {
    let mut n = Node::new(Section, rect(0., 0., 1200., 780.), "Board");
    n.p.border = false;
    n.p.corners = [0.; 4];
    n
}
pub fn example() -> Node {
    let mut root = blank();
    root.p.fill = Some(0xf7f7ef);
    let mut add = |kind, r, label: &str, color, font| {
        let mut n = Node::new(kind, r, label);
        n.p.fill = color;
        n.p.border = false;
        n.p.font = font;
        root.children.push(n)
    };
    add(Ellipse, rect(66., 54., 26., 26.), "", Some(GREEN), 16.);
    add(Text, rect(103., 44., 300., 43.), "Fieldwork", None, 26.);
    add(
        Text,
        rect(722., 44., 220., 46.),
        "Journal       Projects",
        None,
        18.,
    );
    add(
        Button,
        rect(960., 42., 174., 50.),
        "Get in touch",
        Some(INK),
        17.,
    );
    add(
        Text,
        rect(60., 142., 1010., 105.),
        "Studies in form.",
        None,
        82.,
    );
    add(
        Text,
        rect(66., 260., 1050., 42.),
        "An independent studio exploring colour, shape and space.",
        None,
        23.,
    );
    for (i, (name, fill)) in [
        ("Shape studies", 0xfa704d),
        ("Colour in motion", 0x234a40),
        ("Between lines", 0xf5d592),
    ]
    .into_iter()
    .enumerate()
    {
        let mut g = Node::new(Section, rect(66. + 364. * i as f32, 350., 340., 360.), name);
        g.p.fill = None;
        g.p.border = false;
        g.p.corners = [0.; 4];
        let mut poster = Node::new(Box, rect(0., 0., 340., 288.), "Poster");
        poster.p.fill = Some(fill);
        g.children.push(poster);
        for j in 0..3 {
            let mut motif = Node::new(
                if i == 0 { Ellipse } else { Box },
                match i {
                    0 => rect(
                        49. + j as f32 * 42.,
                        37. + j as f32 * 12.,
                        215. - j as f32 * 38.,
                        215. - j as f32 * 38.,
                    ),
                    1 => rect(38. + j as f32 * 79., 42., 112., 205.),
                    _ => rect(
                        52. + j as f32 * 36.,
                        44. + j as f32 * 36.,
                        236. - j as f32 * 72.,
                        244. - j as f32 * 36.,
                    ),
                },
                "Motif",
            );
            motif.p.fill = Some(
                [
                    [0x4b3044, 0xfbcf8a, 0xf98053],
                    [0x508e65, 0x90c686, 0xd0ee9f],
                    [0xbf5036, 0x4b3044, 0xffdf9a],
                ][i][j],
            );
            motif.p.corners = if i == 1 {
                [70., 0., 70., 0.]
            } else {
                [118., 118., 0., 0.]
            };
            g.children.push(motif)
        }
        g.children
            .push(Node::new(Text, rect(0., 300., 340., 56.), name));
        root.children.push(g)
    }
    root
}

// Each operation stores only its inverse. Moving a section never copies its children.
#[derive(Debug)]
pub enum Edit {
    Change(Path, Props),
    Insert(Path, Node),
    Remove(Path),
    Move(Path, usize),
}
impl Edit {
    fn bytes(&self) -> usize {
        fn props(p: &Props) -> usize {
            p.label.capacity()
                + p.binding.capacity()
                + p.polygon.capacity() * size_of::<Point>()
                + p.controls.capacity() * size_of::<[Point; 2]>()
        }
        fn node(n: &Node) -> usize {
            props(&n.p)
                + n.lines.heap_bytes()
                + n.children.capacity() * size_of::<Node>()
                + n.children.iter().map(node).sum::<usize>()
        }
        let (path, heap) = match self {
            Self::Change(p, s) => (p, props(s)),
            Self::Insert(p, n) => (p, node(n)),
            Self::Remove(p) | Self::Move(p, _) => (p, 0),
        };
        size_of::<Self>() + path.capacity() * size_of::<usize>() + heap
    }
}
pub struct Scene {
    pub root: Node,
    pub selected: Path,
    undo: VecDeque<Edit>,
    redo: Vec<Edit>,
    pub revision: u64,
    pub viewport: u16,
}
impl Scene {
    pub fn new(mut root: Node) -> Self {
        root.reflow(f32::INFINITY);
        Self {
            viewport: 0,
            root,
            selected: vec![],
            undo: VecDeque::new(),
            redo: vec![],
            revision: 0,
        }
    }
    pub fn layout(&mut self) {
        let width = if self.viewport == 0 {
            f32::INFINITY
        } else {
            self.viewport as f32
        };
        self.root.reflow(width)
    }
    pub fn in_grid(&self) -> bool {
        self.selected
            .split_last()
            .is_some_and(|(_, parent)| self.root.get(parent).unwrap().p.grid.is_some())
    }
    pub fn current(&self) -> &Node {
        self.root.get(&self.selected).unwrap()
    }
    pub fn props(&mut self) -> &mut Props {
        &mut self.root.get_mut(&self.selected).unwrap().p
    }
    fn trim_history(&mut self) {
        // Account for removed subtrees as well as path and string heap capacity.
        let mut total = self
            .undo
            .iter()
            .chain(self.redo.iter())
            .map(Edit::bytes)
            .sum::<usize>();
        while self.undo.len() + self.redo.len() > 160 || total > 32 * 1024 * 1024 {
            let e = if let Some(e) = self.undo.pop_front() {
                e
            } else if !self.redo.is_empty() {
                self.redo.remove(0)
            } else {
                break;
            };
            total = total.saturating_sub(e.bytes())
        }
    }
    pub fn record(&mut self, edit: Edit) {
        self.undo.push_back(edit);
        self.redo.clear();
        self.revision += 1;
        self.trim_history();
        self.layout()
    }
    /// Do not silently crop children at a section boundary. The same bounds
    /// apply to pointer movement, keyboard nudge and typed coordinates.
    pub fn constrain(&mut self) {
        let area = self
            .selected
            .split_last()
            .map(|(_, parent)| self.root.get(parent).unwrap().p.r);
        // A managed item has no absolute bounds to clamp to its parent.
        if self.in_grid() {
            return;
        }
        let mut min = (1f32, 1f32);
        if self.current().p.grid.is_none() {
            for v in &self.current().children {
                let r = v.p.r;
                min.0 = min.0.max(r.x + r.w);
                min.1 = min.1.max(r.y + r.h);
            }
        }
        let r = &mut self.props().r;
        r.w = r.w.max(min.0);
        r.h = r.h.max(min.1);
        if let Some(a) = area {
            r.w = r.w.min(a.w);
            r.h = r.h.min(a.h);
            r.x = r.x.clamp(0., (a.w - r.w).max(0.));
            r.y = r.y.clamp(0., (a.h - r.h).max(0.));
        }
    }
    pub fn changed(&mut self, before: Props) {
        if self.current().p == before {
            return;
        }
        self.constrain();
        if self.current().p != before {
            self.record(Edit::Change(self.selected.clone(), before))
        }
    }
    fn apply(&mut self, edit: Edit) -> Edit {
        match edit {
            Edit::Change(path, old) => {
                self.selected = path.clone();
                Edit::Change(path, std::mem::replace(self.props(), old))
            }
            Edit::Insert(path, node) => {
                let (&at, parent) = path.split_last().unwrap();
                self.root.get_mut(parent).unwrap().children.insert(at, node);
                self.selected = path.clone();
                Edit::Remove(path)
            }
            Edit::Remove(path) => {
                let (&at, parent) = path.split_last().unwrap();
                self.selected = parent.to_vec();
                let removed = self.root.get_mut(parent).unwrap().children.remove(at);
                Edit::Insert(path, removed)
            }
            Edit::Move(mut path, to) => {
                let from = path.pop().unwrap();
                let nodes = &mut self.root.get_mut(&path).unwrap().children;
                let item = nodes.remove(from);
                nodes.insert(to, item);
                path.push(to);
                self.selected = path.clone();
                Edit::Move(path, from)
            }
        }
    }
    pub fn execute(&mut self, edit: Edit) {
        let undo = self.apply(edit);
        self.record(undo)
    }
    pub fn step(&mut self, forward: bool) {
        if (forward && self.redo.is_empty()) || (!forward && self.undo.is_empty()) {
            return;
        }
        self.revision += 1;
        if forward {
            if let Some(edit) = self.redo.pop() {
                let e = self.apply(edit);
                self.undo.push_back(e)
            }
        } else if let Some(edit) = self.undo.pop_back() {
            let e = self.apply(edit);
            self.redo.push(e)
        }
        self.trim_history();
        self.layout()
    }
    pub fn add(&mut self, mut parent: Path, node: Node) {
        if !node.valid(parent.len() + 1) || node.count() + self.root.count() > 20001 {
            return;
        }
        parent.push(self.root.get(&parent).unwrap().children.len());
        self.execute(Edit::Insert(parent, node));
        self.constrain();
        if self.current().p.grid.is_some() || self.current().p.paragraph.is_some() {
            self.layout()
        }
    }
    pub fn remove(&mut self) {
        if !self.selected.is_empty() {
            self.execute(Edit::Remove(self.selected.clone()))
        }
    }
    pub fn arrange(&mut self, dir: i32) {
        if let Some((&from, parent)) = self.selected.split_last() {
            let end = self.root.get(parent).unwrap().children.len() - 1;
            let to = (from as i32 + dir).clamp(0, end as i32) as usize;
            if to != from {
                self.execute(Edit::Move(self.selected.clone(), to))
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_history() {
        let mut s = Scene::new(blank());
        s.add(
            vec![],
            Node::new(Section, rect(70., 20., 600., 400.), "Card"),
        );
        s.add(vec![0], Node::new(Button, rect(10., 10., 80., 40.), "Go"));
        assert_eq!(s.root.hit((85., 39.), &mut 0), Some(vec![0, 0]));
        s.selected = vec![0];
        let old = s.current().p.clone();
        s.props().r.x += 45.;
        s.changed(old);
        assert_eq!(s.root.world(&[0, 0]).x, 125.);
        s.remove();
        s.step(false);
        s.step(false);
        assert_eq!(s.root.world(&[0, 0]).x, 80.);
        s.step(true);
        s.step(true);
        assert!(s.root.children.is_empty())
    }
    #[test]
    fn boundaries_and_history() {
        let mut s = Scene::new(blank());
        s.add(
            vec![],
            Node::new(Section, rect(15., 15., 240., 140.), "Card"),
        );
        s.add(
            vec![0],
            Node::new(Button, rect(200., -10., 110., 70.), "Button"),
        );
        assert_eq!(s.current().p.r, rect(130., 0., 110., 70.));
        s.selected = vec![0];
        let before = s.current().p.clone();
        s.props().r.w = 75.;
        s.changed(before);
        assert_eq!(s.current().p.r.w, 240.);
        for _ in 0..500 {
            let p = s.current().p.clone();
            s.props().r.x += 1.;
            s.changed(p);
        }
        assert_eq!(s.undo.len(), 160);
    }
    #[test]
    fn layer_order() {
        let mut s = Scene::new(blank());
        for t in ["one", "two", "three"] {
            s.add(vec![], Node::new(Text, rect(0., 0., 100., 20.), t))
        }
        s.arrange(-100);
        assert_eq!(s.root.children[0].p.label, "three");
        s.step(false);
        assert_eq!(s.selected, [2]);
        s.step(true);
        assert_eq!(s.selected, [0]);
    }
}
