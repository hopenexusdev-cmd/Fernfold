//! Responsive sections use the same track rule as the generated CSS.
//! Only authored geometry goes into projects and history. Preview widths
//! resolve into temporary frames, never back into the user's free layout.
use crate::scene::{Kind, Node, Rect};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grid {
    pub minimum: u16,
    pub gap: u16,
    pub padding: u16,
}
impl Default for Grid {
    fn default() -> Self {
        Self {
            minimum: 280,
            gap: 16,
            padding: 20,
        }
    }
}
impl Grid {
    pub fn valid(self) -> bool {
        (32..=4096).contains(&self.minimum) && self.gap <= 256 && self.padding <= 128
    }
    pub fn columns(self, width: f32, visible: usize) -> usize {
        let gap = self.gap as f32;
        let space = (width - 2. * self.inset(width)).max(0.);
        let slots = ((space + gap) / (self.minimum as f32 + gap)).floor() as usize;
        slots.max(1).min(visible.max(1))
    }
    // Padding is capped by the assigned width for narrow nested cells.
    fn inset(self, width: f32) -> f32 {
        (self.padding as f32).min(width * 0.25)
    }
    pub fn css(self, fixed: Option<f32>) -> String {
        // Percentage padding resolves against the containing block in CSS. When
        // a panel has a smaller maximum width, also cap padding to that panel.
        let cap = fixed
            .filter(|w| w * 0.25 < self.padding as f32)
            .map(|w| format!(",{}px", w * 0.25))
            .unwrap_or_default();
        format!("display:grid;white-space:normal;align-items:start;align-content:start;grid-template-columns:repeat(auto-fit,minmax(min(100%,{}px),1fr));gap:{}px;padding:min({}px,25%{cap});min-height:80px;height:auto;",self.minimum,self.gap,self.padding)
    }
    pub fn parse(tracks: &str, gap: &str, padding: &str) -> Option<Self> {
        let tracks = tracks.replace(char::is_whitespace, "");
        let minimum = tracks
            .strip_prefix("repeat(auto-fit,minmax(min(100%,")
            .and_then(|v| v.strip_suffix("px),1fr))"))
            .or_else(|| {
                tracks
                    .strip_prefix("repeat(auto-fit,minmax(")?
                    .strip_suffix("px,1fr))")
            })?
            .parse()
            .ok()?;
        let px = |s: &str| {
            if matches!(s, "" | "0") {
                Some(0)
            } else {
                s.strip_suffix("px")?.parse().ok()
            }
        };
        let gap = px(gap)?;
        let padding = if let Some(v) = padding.strip_prefix("min(") {
            v.split_once("px,25%")?.0.parse().ok()?
        } else {
            px(padding)?
        };
        let g = Self {
            minimum,
            gap,
            padding,
        };
        g.valid().then_some(g)
    }
}

impl Node {
    pub fn content_scale(&self) -> f32 {
        if self.p.scale_group && self.p.grid.is_none() {
            self.frame().w / self.p.r.w
        } else {
            1.
        }
    }
    pub fn local_scale(&self, path: &[usize]) -> f32 {
        let mut node = self;
        let mut scale = self.content_scale();
        for &i in path {
            node = &node.children[i];
            scale *= node.content_scale();
        }
        scale
    }
    pub fn frame(&self) -> Rect {
        self.resolved.unwrap_or(self.p.r)
    }
    pub fn reflow(&mut self, viewport: f32) {
        let width = if self.p.grid.is_some() {
            Some(self.p.r.w.min(viewport))
        } else {
            None
        };
        self.layout(width, 0., 0.);
    }
    fn layout(&mut self, assigned: Option<f32>, x: f32, y: f32) {
        let mut r = self.p.r;
        if let Some(width) = assigned {
            r.x = x;
            r.y = y;
            r.w = width;
            if matches!(self.p.kind, Kind::Box | Kind::Ellipse | Kind::Ink) || self.p.scale_group {
                r.h = self.p.r.h * (width / self.p.r.w)
            }
        }
        if let Some(grid) = self.p.grid {
            let padding = grid.inset(r.w);
            let gap = grid.gap as f32;
            let count = self.children.iter().filter(|c| !c.p.hidden).count();
            let cols = grid.columns(r.w, count);
            let track = ((r.w - 2. * padding - gap * (cols - 1) as f32) / cols as f32).max(0.);
            let mut row_y = padding;
            let mut row_h = 0f32;
            let mut col = 0;
            for child in &mut self.children {
                if child.p.hidden {
                    child.resolved = None;
                    continue;
                }
                if col == cols {
                    row_y += row_h + gap;
                    row_h = 0.;
                    col = 0
                }
                child.layout(Some(track), padding + col as f32 * (track + gap), row_y);
                row_h = row_h.max(child.frame().h);
                col += 1;
            }
            r.h = (row_y + row_h + padding).max(80.);
            self.resolved = Some(r)
        } else {
            if let Some(para) = self.p.paragraph {
                r.h =
                    r.h.max(para.leading * self.lines.resolve(&self.p, r.w) as f32);
                self.resolved = Some(r);
            } else {
                self.resolved = assigned.map(|_| r);
            }
            for child in &mut self.children {
                if child.p.kind == Kind::Section || child.p.paragraph.is_some() {
                    child.layout(None, 0., 0.)
                } else {
                    child.resolved = None
                }
            }
        }
    }
}

/// A new, editable page to exercise real layout changes without touching an
/// existing design. Each card is its own one-column section.
pub fn starter() -> Node {
    use crate::scene::{blank, rect, GREEN, INK};
    let mut root = blank();
    root.p.label = "Fieldwork collection".into();
    root.p.fill = Some(0xeff4f0);
    root.p.grid = Some(Grid::default());
    for (i, (name, accent, subtitle)) in [
        ("Fern", 0xb8df95, "Study 01   /   Botanical"),
        ("Clover", 0xffb48c, "Study 02   /   Contour"),
        ("Iris", 0xc5bef2, "Study 03   /   Rhythm"),
        ("Alder", 0xffd18b, "Study 04   /   Canopy"),
        ("Reed", 0x91d8c0, "Study 05   /   Flow"),
        ("Fennel", 0xf6b4bf, "Study 06   /   Structure"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut card = Node::new(
            Kind::Section,
            rect(
                20. + (i % 3) as f32 * 390.,
                20. + (i / 3) as f32 * 370.,
                360.,
                350.,
            ),
            name,
        );
        card.p.grid = Some(Grid {
            minimum: 600,
            gap: 8,
            padding: 16,
        });
        let mut drawing = Node::new(Kind::Ink, rect(16., 16., 328., 152.), "Illustration");
        drawing.p.ink = if i % 2 == 0 { GREEN } else { INK };
        drawing.p.fill = Some(accent);
        drawing.p.font = 3.;
        drawing.p.polygon = vec![(0.02, 0.92), (0.5, 0.18), (0.98, 0.92)];
        let lift = i as f32 * 0.16;
        drawing.p.controls = vec![
            [(0.03, 0.06 + lift), (0.34, 0.88 - lift)],
            [(0.66, 0.08 + lift), (0.96, 0.84 - lift)],
        ];
        card.children.push(drawing);
        let mut title = Node::new(Kind::Text, rect(16., 176., 328., 36.), name);
        title.p.strong = true;
        title.p.font = 26.;
        card.children.push(title);
        let mut sub = Node::new(Kind::Text, rect(16., 220., 328., 26.), subtitle);
        sub.p.font = 14.;
        sub.p.ink = 0x536a61;
        card.children.push(sub);
        let mut option = Node::new(
            Kind::Check,
            rect(16., 254., 328., 42.),
            &format!("Select {name}"),
        );
        option.p.binding = "studies".into();
        option.p.fill = Some(0xf1f6f2);
        card.children.push(option);
        root.children.push(card);
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{blank, rect};
    #[test]
    fn legacy_files_and_grid_validation() {
        let old = crate::scene::example();
        let json = serde_json::to_string(&old).unwrap();
        assert!(!json.contains("\"grid\"") && !json.contains("\"resolved\""));
        let mut restored: Node = serde_json::from_str(&json).unwrap();
        restored.reflow(390.);
        assert_eq!(restored.frame(), old.p.r);
        restored.p.grid = Some(Grid {
            minimum: 0,
            ..Grid::default()
        });
        assert!(!restored.valid(0));
    }
    #[test]
    fn switches_at_exact_track_boundary() {
        let grid = Grid::default();
        assert_eq!(grid.columns(615., 5), 1);
        assert_eq!(grid.columns(616., 5), 2);
        assert_eq!(grid.columns(912., 5), 3);
        assert_eq!(grid.columns(1200., 2), 2);
        assert_eq!(grid.columns(24., 3), 1);
    }
    #[test]
    fn nested_grid_reflows_without_editing_source() {
        let mut page = blank();
        page.p.grid = Some(Grid::default());
        let mut panel = Node::new(Kind::Section, rect(10., 30., 420., 200.), "Panel");
        panel.p.grid = Some(Grid {
            minimum: 170,
            gap: 12,
            padding: 12,
        });
        for i in 0..3 {
            panel.children.push(Node::new(
                Kind::Input,
                rect(10., i as f32 * 48., 160., 40.),
                "Name",
            ))
        }
        page.children = vec![panel.clone(), panel];
        let original = serde_json::to_string(&page).unwrap();
        page.reflow(1200.);
        assert_eq!(page.world(&[1]).x, 608.);
        page.reflow(390.);
        assert_eq!(page.world(&[1]).x, 20.);
        assert_eq!(page.world(&[0, 1]).y, 84.);
        assert_eq!(page.hit((32., 85.), &mut 0), Some(vec![0, 1]));
        assert_eq!(original, serde_json::to_string(&page).unwrap());
        page.children[0].p.hidden = true;
        page.reflow(1200.);
        assert_eq!(page.world(&[1]).w, 1160.);
    }
}
