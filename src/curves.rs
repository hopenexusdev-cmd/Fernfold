//! Geometry in CSS pixels. A cubic is consumed unchanged by GDI+ and SVG.
use crate::scene::*;
pub type Cubic = [Point; 4];
pub fn lerp(a: Point, b: Point, t: f32) -> Point {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}
pub fn at([a, b, c, d]: Cubic, t: f32) -> Point {
    let (u, v, w) = (lerp(a, b, t), lerp(b, c, t), lerp(c, d, t));
    lerp(lerp(u, v, t), lerp(v, w, t), t)
}
pub fn split([a, b, c, d]: Cubic) -> (Cubic, Cubic) {
    let (u, v, w) = (lerp(a, b, 0.5), lerp(b, c, 0.5), lerp(c, d, 0.5));
    let (l, r) = (lerp(u, v, 0.5), lerp(v, w, 0.5));
    let m = lerp(l, r, 0.5);
    ([a, u, l, m], [m, r, w, d])
}
pub fn mapped(c: Cubic, r: Rect) -> Cubic {
    c.map(|(x, y)| (r.x + r.w * x, r.y + r.h * y))
}
impl Props {
    pub fn segments(&self) -> impl Iterator<Item = Cubic> + '_ {
        self.polygon.windows(2).enumerate().map(|(i, w)| {
            let [a, b] = self.controls[i];
            [w[0], a, b, w[1]]
        })
    }
    pub fn bisect(&mut self, i: usize) {
        let (a, b) = split(self.segments().nth(i).unwrap());
        self.polygon.insert(i + 1, a[3]);
        self.controls[i] = [a[1], a[2]];
        self.controls.insert(i + 1, [b[1], b[2]]);
    }
    /// The convex hull of endpoints and handles bounds every point on the curve.
    /// Pad it for round caps. Reframing changes no point in parent coordinates.
    pub fn frame_ink(&mut self) {
        let r = self.r;
        let all = self
            .polygon
            .iter_mut()
            .chain(self.controls.iter_mut().flatten());
        let (mut x, mut y, mut right, mut bottom) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for v in all {
            v.0 = r.x + v.0 * r.w;
            v.1 = r.y + v.1 * r.h;
            x = x.min(v.0);
            y = y.min(v.1);
            right = right.max(v.0);
            bottom = bottom.max(v.1)
        }
        self.r = rect(x, y, right - x, bottom - y).pad(self.font / 2. + 1.);
        for v in self
            .polygon
            .iter_mut()
            .chain(self.controls.iter_mut().flatten())
        {
            v.0 = (v.0 - self.r.x) / self.r.w;
            v.1 = (v.1 - self.r.y) / self.r.h
        }
    }
    pub fn smooth(&mut self, curved: bool) {
        let v = &self.polygon;
        self.controls = (0..v.len() - 1)
            .map(|i| {
                let a = v[i];
                let b = v[i + 1];
                if !curved {
                    return [lerp(a, b, 1. / 3.), lerp(a, b, 2. / 3.)];
                }
                let p = v[i.saturating_sub(1)];
                let q = v[(i + 2).min(v.len() - 1)];
                [
                    (a.0 + (b.0 - p.0) / 6., a.1 + (b.1 - p.1) / 6.),
                    (b.0 - (q.0 - a.0) / 6., b.1 - (q.1 - a.1) / 6.),
                ]
            })
            .collect();
        self.frame_ink()
    }
    pub fn hits_ink(&self, pt: Point) -> bool {
        let mut inside = false;
        let mut last = self.polygon[0];
        let first = (self.r.x + last.0 * self.r.w, self.r.y + last.1 * self.r.h);
        last = first;
        let mut edge = |b: Point| {
            let (x, y) = last;
            last = b;
            let (dx, dy) = (b.0 - x, b.1 - y);
            let t = (((pt.0 - x) * dx + (pt.1 - y) * dy) / (dx * dx + dy * dy).max(0.0001))
                .clamp(0., 1.);
            if (y > pt.1) != (b.1 > pt.1) && pt.0 < x + (pt.1 - y) * dx / dy {
                inside = !inside
            }
            (pt.0 - x - dx * t).hypot(pt.1 - y - dy * t) < self.font * 0.5 + 4.
        };
        for seg in self.segments() {
            let c = mapped(seg, self.r);
            for k in 1..=24 {
                if edge(at(c, k as f32 / 24.)) {
                    return true;
                }
            }
        }
        self.fill.is_some() && (edge(first) || inside)
    }
}
pub fn stroke(points: &[Point], s: f32) -> Option<Node> {
    if points.len() < 2 {
        return None;
    }
    // Iterative Ramer-Douglas-Peucker reduction bounds the screen-space error.
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    let mut stack = vec![(0, points.len() - 1)];
    while let Some((i, j)) = stack.pop() {
        let (x, y) = points[i];
        let (dx, dy) = (points[j].0 - x, points[j].1 - y);
        let mut best = 1.15 / s;
        let mut at = None;
        for (k, &(u, v)) in points.iter().enumerate().take(j).skip(i + 1) {
            let (a, b) = (u - x, v - y);
            let t = ((a * dx + b * dy) / (dx * dx + dy * dy).max(0.0001)).clamp(0., 1.);
            let distance = (a - dx * t).hypot(b - dy * t);
            if distance > best {
                at = Some(k);
                best = distance
            }
        }
        if let Some(k) = at {
            keep[k] = true;
            stack.push((i, k));
            stack.push((k, j))
        }
    }
    let mut n = Node::new(Kind::Ink, rect(0., 0., 1., 1.), "Drawing");
    n.p.font = 4.;
    n.p.ink = GREEN;
    n.p.polygon = points
        .iter()
        .zip(keep)
        .filter_map(|(v, k)| k.then_some(*v))
        .collect();
    n.p.smooth(false);
    Some(n)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_preserves_path() {
        let c = [(0., 0.), (120., 30.), (40., -70.), (210., 15.)];
        let (l, r) = split(c);
        for n in 0..=100 {
            let t = n as f32 / 100.;
            let a = at(c, t);
            let b = if t < 0.5 {
                at(l, 2. * t)
            } else {
                at(r, 2. * t - 1.)
            };
            assert!((a.0 - b.0).hypot(a.1 - b.1) < 0.001)
        }
    }
    #[test]
    fn handle_moves_leave_other_points_in_place() {
        let mut n = stroke(&[(40., 20.), (140., 20.)], 1.).unwrap();
        n.p.controls[0][0].1 += 16.;
        n.p.frame_ink();
        let c = mapped(n.p.segments().next().unwrap(), n.p.r);
        assert!((c[0].1 - 20.).abs() < 0.001);
        assert!((c[3].0 - 140.).abs() < 0.001);
        assert!(n.p.hits_ink(at(c, 0.5)))
    }
}
