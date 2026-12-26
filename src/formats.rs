use crate::scene::*;
use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use std::{
    io::{Read, Write},
    path::Path as File,
};
use Kind::*;

pub type Result<T> = std::result::Result<T, std::boxed::Box<dyn std::error::Error>>;
pub fn atomic(path: &File, data: &[u8]) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().ok_or("Invalid location")?)?;
    tmp.write_all(data)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}
const MAX: u64 = 24 * 1024 * 1024;
pub fn save(path: &File, root: &Node) -> Result<()> {
    if !root.valid(0) || root.count() > 20001 || root.p.hidden || root.p.locked {
        return Err("Project exceeds editing limits".into());
    }
    let mut z = ZlibEncoder::new(b"FERN0001".to_vec(), Compression::fast());
    serde_json::to_writer(&mut z, root)?;
    z.flush()?;
    if z.total_in() > MAX {
        return Err("Project is too large".into());
    }
    let blob = z.finish()?;
    if blob.len() as u64 > MAX {
        return Err("Project is too large".into());
    }
    atomic(path, &blob)
}
pub fn open(path: &File) -> Result<Node> {
    if std::fs::metadata(path)?.len() > MAX {
        return Err("File exceeds 24 MiB".into());
    }
    let bytes = std::fs::read(path)?;
    let n = if let Some(data) = bytes.strip_prefix(b"FERN0001") {
        serde_json::from_reader(ZlibDecoder::new(data).take(MAX + 1))?
    } else {
        let s = std::str::from_utf8(&bytes)?;
        match path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase()
            .as_str()
        {
            "htm" | "html" => from_html(s)?,
            "xml" => android(s)?,
            _ => return Err("Choose a .fern, .html or Android hierarchy .xml file".into()),
        }
    };
    if n.p.kind != Section || n.p.hidden || n.p.locked || n.count() > 20001 || !n.valid(0) {
        return Err("Invalid or oversized scene".into());
    }
    Ok(n)
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
/// Export only the representation used in a page. No runtime or app state.
pub fn component(n: &Node) -> String {
    let mut s = String::new();
    write_node(n, &mut s, true, false);
    if n.p.kind == Section && !s.is_empty() {
        s = s.replacen("<main ", "<section ", 1);
        if s.ends_with("</main>") {
            s.truncate(s.len() - 7);
            s.push_str("</section>")
        }
    }
    s
}
pub fn placed(n: &Node) -> String {
    in_parent(n, false)
}
pub fn in_parent(n: &Node, flow: bool) -> String {
    let mut s = String::new();
    write_node(n, &mut s, false, flow);
    s
}
pub fn page(n: &Node) -> String {
    let mut content = String::new();
    write_node(n, &mut content, true, false);
    format!("<!doctype html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\">\n  <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n  <title>{}</title>\n</head>\n<body style=\"margin:0\">\n{}\n</body>\n</html>",escape(&n.p.label),content)
}
pub fn link_ok(s: &str) -> bool {
    !s.contains(['\r', '\n', '\t', '\\'])
        && (s.starts_with('#')
            || s.starts_with("https://")
            || (s.starts_with('/') && !s.starts_with("//")))
}
pub fn vector(n: &Node) -> bool {
    matches!(n.p.kind, Ink | Box | Ellipse)
}
fn svg(p: &Props, root: bool, flow: bool) -> String {
    use std::fmt::Write;
    let r = p.r;
    let num = |n: f32| {
        if (n - n.round()).abs() < 0.0005 {
            n.round()
        } else {
            n
        }
    };
    let r = rect(num(r.x), num(r.y), num(r.w), num(r.h));
    let (w, h) = (r.w, r.h);
    let fill = p
        .fill
        .map(|v| format!("#{v:06x}"))
        .unwrap_or_else(|| "none".into());
    let stroke = if p.border { "#cedbd5" } else { "none" };
    let style = if flow {
        "display:block;width:100%;height:auto;min-width:0;align-self:start".into()
    } else if root {
        "display:block;max-width:100%;height:auto".into()
    } else {
        format!(
            "display:block;position:absolute;left:{}px;top:{}px;width:{w}px;height:{h}px",
            r.x, r.y
        )
    };
    let mut s=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" role=\"img\" aria-label=\"{}\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\"\n  style=\"{style}\">\n  ",escape(&p.label));
    if !p.polygon.is_empty() {
        let points = p
            .polygon
            .iter()
            .map(|(x, y)| format!("{},{}", x * w, y * h))
            .collect::<Vec<_>>()
            .join(" ");
        if p.kind == Ink {
            let mut path = String::new();
            for (i, segment) in p.segments().enumerate() {
                let [a, b, c, d] = crate::curves::mapped(segment, rect(0., 0., w, h))
                    .map(|(x, y)| (num(x), num(y)));
                if i == 0 {
                    write!(path, "M {} {} ", a.0, a.1).unwrap()
                }
                write!(
                    path,
                    "\n    C {} {} {} {} {} {} ",
                    b.0, b.1, c.0, c.1, d.0, d.1
                )
                .unwrap()
            }
            if p.fill.is_some() {
                path.push('Z')
            }
            write!(s,"<path d=\"{path}\" fill=\"{fill}\" fill-rule=\"evenodd\" stroke=\"#{:06x}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",p.ink,p.font).unwrap()
        } else {
            write!(s,"<polygon points=\"{points}\" fill=\"{fill}\" fill-rule=\"evenodd\" stroke=\"{stroke}\"/>").unwrap()
        }
    } else if p.kind == Ellipse {
        let (x, y) = (w / 2., h / 2.);
        write!(s,"<ellipse cx=\"{x}\" cy=\"{y}\" rx=\"{x}\" ry=\"{y}\" fill=\"{fill}\" stroke=\"{stroke}\"/>").unwrap()
    } else {
        let [a, b, c, d] = p.corners.map(|t| t.min(w.min(h) / 2.));
        write!(s,"<path fill=\"{fill}\" stroke=\"{stroke}\" d=\"M {a} 0 H {} A {b} {b} 0 0 1 {w} {b} V {} A {c} {c} 0 0 1 {} {h} H {d} A {d} {d} 0 0 1 0 {} V {a} A {a} {a} 0 0 1 {a} 0 Z\"/>",w-b,h-c,w-c,h-d).unwrap()
    }
    s.push_str("\n</svg>");
    s
}
pub fn checks(n: &Node) -> Vec<String> {
    fn visit(n: &Node, issues: &mut Vec<String>, scale: f32) {
        if issues.len() >= 10 {
            return;
        }
        let p = &n.p;
        let issues_contain_scale_warning = issues.iter().any(|v| v.contains("Scale to fit needs"));
        let mut warn = |issue: &str| {
            issues.push(format!(
                "{} — {issue}",
                p.label.chars().take(32).collect::<String>()
            ))
        };
        if p.kind == Select && p.label.split('|').count() == 1 {
            warn("add options separated by |")
        }
        if p.kind == Button && p.binding.is_empty() {
            warn("button needs an app handler or a link")
        }
        if p.kind == Button && !p.binding.is_empty() && !link_ok(&p.binding) {
            warn("unsupported link will be omitted")
        }
        if p.kind == Ink
            && p.polygon.iter().any(|(x, y)| {
                x.min(1. - x) * p.r.w + 0.01 < p.font / 2.
                    || y.min(1. - y) * p.r.h + 0.01 < p.font / 2.
            })
        {
            warn("stroke may clip at its edge")
        }
        if matches!(p.kind, Input | Radio | Select | Check) && p.binding.trim().is_empty() {
            warn("set a field name to include this value in a form")
        }
        if p.paragraph.is_some() && n.lines.failed {
            warn("Windows could not measure this paragraph. Check line breaks before export")
        }
        if p.paragraph.is_some_and(|a| a.leading < p.font) {
            warn("line height is smaller than the font size")
        }
        if matches!(p.kind, Input | Radio | Select | Check | Button | Text)
            && p.paragraph.is_none()
            && p.font * 1.2 > p.r.h
        {
            warn("text may be clipped vertically")
        }
        if p.kind == Text
            && p.paragraph.is_none()
            && p.label.chars().count() as f32 * p.font * 0.55 > n.frame().w
        {
            warn("check the text width in your browser")
        }
        if matches!(p.kind, Input | Button | Select | Radio | Check) && n.frame().w * scale < 64. {
            warn("control is narrower than 64 px at this width")
        }
        if n.content_scale() != 1. && !issues_contain_scale_warning {
            warn("Scale to fit needs browser support for scale(calc(100cqw / 1px)). Check on your target device")
        }
        if matches!(p.kind, Text | Input | Radio | Select | Button | Check)
            && scale < 1.
            && scale * p.font < 12.
        {
            warn("scaled text is under 12 px. Use Auto grid or a larger font")
        }
        if !p.polygon.is_empty() && !n.children.is_empty() {
            warn("custom outline clips its contents")
        }
        for child in n.children.iter().filter(|c| !c.p.hidden) {
            let r = child.frame();
            let outer = if p.scale_group && p.grid.is_none() {
                p.r
            } else {
                n.frame()
            };
            if r.x < 0. || r.y < 0. || r.x + r.w > outer.w + 0.01 || r.y + r.h > outer.h + 0.01 {
                issues.push(format!(
                    "{} — extends past its section",
                    child.p.label.chars().take(32).collect::<String>()
                ))
            }
            if issues.len() >= 10 {
                break;
            }
            visit(child, issues, scale * n.content_scale())
        }
    }
    let mut out = vec![];
    if n.p.hidden {
        out.push("Selection is hidden".into())
    }
    visit(n, &mut out, 1.);
    out
}
fn write_node(n: &Node, out: &mut String, root: bool, flow: bool) {
    use std::fmt::Write;
    let p = &n.p;
    if p.hidden {
        return;
    }
    if vector(n) {
        out.push_str(&svg(p, root, flow));
        return;
    }
    if flow && p.scale_group && p.grid.is_none() {
        // Keep one coordinate system for all descendants, including controls.
        let (w, h) = (p.r.w, p.r.h);
        let content = component(n).replacen(
            "position:relative;",
            &format!(
                "position:absolute;transform-origin:0 0;transform:scale(calc(100cqw / {w}px));"
            ),
            1,
        );
        write!(out,"<div style=\"position:relative;container-type:inline-size;min-width:0;width:100%;aspect-ratio:{w}/{h};align-self:start;overflow:hidden\">{content}</div>").unwrap();
        return;
    }
    let mut r = p.r;
    if root {
        r.x = 0.;
        r.y = 0.
    }
    let tag = if p.kind == Button && link_ok(&p.binding) {
        "a"
    } else if root && p.kind == Section {
        "main"
    } else {
        match p.kind {
            Section => "section",
            Button => "button",
            Input => "input",
            Select => "select",
            Check | Radio => "label",
            _ => "div",
        }
    };
    let label = escape(&p.label);
    let bg = p
        .fill
        .map(|v| format!("#{v:06x}"))
        .unwrap_or_else(|| "transparent".into());
    let mut css = String::new();
    if flow {
        css.push_str("position:relative;width:100%;min-width:0;align-self:start;");
    } else {
        let position = if root { "relative" } else { "absolute" };
        write!(css, "position:{position};left:{}px;top:{}px;", r.x, r.y).unwrap();
        if root && p.grid.is_some() {
            write!(css, "width:100%;max-width:{}px;", r.w).unwrap()
        } else {
            write!(css, "width:{}px;", r.w).unwrap()
        }
    }
    if let Some(grid) = p.grid {
        css.push_str(&grid.css((!flow).then_some(r.w)));
    } else if p.paragraph.is_some() {
        write!(css,"height:auto;min-height:{}px;display:block;padding:0;white-space:pre-wrap;overflow-wrap:anywhere;",r.h).unwrap();
    } else {
        let display = if p.kind == Section { "block" } else { "flex" };
        let padding = if matches!(p.kind, Input | Select) {
            "0 12px"
        } else {
            "0"
        };
        write!(
            css,
            "height:{}px;display:{display};align-items:center;padding:{padding};white-space:pre;",
            r.h
        )
        .unwrap()
    }
    let shadow = if p.border {
        "inset 0 0 0 1px #cedbd5"
    } else {
        "none"
    };
    write!(css,"background:{bg};color:#{:06x};font:{} {}px 'Segoe UI',sans-serif;overflow:hidden;box-sizing:border-box;border:none;margin:0;box-shadow:{shadow};",p.ink,if p.strong{700}else{400},p.font).unwrap();
    if let Some(a) = p.paragraph {
        write!(
            css,
            "line-height:{}px;text-align:{};",
            a.leading,
            a.alignment()
        )
        .unwrap();
    }
    if p.kind == Button {
        css.push_str("justify-content:center;text-decoration:none;")
    }
    if !p.polygon.is_empty() {
        let points = p
            .polygon
            .iter()
            .map(|(x, y)| format!("{}% {}%", x * 100., y * 100.))
            .collect::<Vec<_>>()
            .join(",");
        write!(css, "clip-path:polygon(evenodd,{points});").unwrap();
    } else if p.kind == Ellipse {
        css.push_str("border-radius:50%;")
    } else {
        // Paragraphs and grids grow after layout. Their authored height is
        // only a minimum, so let CSS constrain corners to the actual box.
        let [a, b, c, d] = if p.paragraph.is_some() || p.grid.is_some() {
            p.corners
        } else {
            p.corners.map(|v| v.min(r.w.min(r.h) / 2.))
        };
        write!(css, "border-radius:{a}px {b}px {c}px {d}px;").unwrap()
    }
    let css = css
        .replace(";background:", ";\n  background:")
        .replace(";display:", ";\n  display:")
        .replace(";box-sizing:", ";\n  box-sizing:")
        .replace(";border-radius:", ";\n  border-radius:")
        .replace(";grid-template-columns:", ";\n  grid-template-columns:")
        .replace(";gap:", ";\n  gap:")
        .replace(";clip-path:", ";\n  clip-path:");
    write!(out, "<{tag} style=\"{css}\"").unwrap();
    let binding = escape(&p.binding);
    let name = if binding.is_empty() {
        String::new()
    } else {
        format!(" name=\"{binding}\"")
    };
    if tag == "a" {
        write!(out, " href=\"{binding}\"").unwrap()
    }
    if tag == "button" {
        out.push_str(" type=\"button\"")
    }
    if matches!(p.kind, Input | Select) {
        write!(out, "{name} aria-label=\"{label}\"").unwrap()
    }
    if p.kind == Section {
        write!(out, " aria-label=\"{label}\"").unwrap()
    }
    if p.kind == Input {
        write!(out, " placeholder=\"{label}\">").unwrap();
        return;
    }
    out.push('>');
    match p.kind {
        Check | Radio => {
            let t = if p.kind == Check { "checkbox" } else { "radio" };
            write!(out, "<input type=\"{t}\"{name} value=\"{label}\"> {label}").unwrap()
        }
        Select => {
            for item in label.split('|') {
                write!(out, "<option>{}</option>", item.trim()).unwrap()
            }
        }
        Button | Text => out.push_str(&label),
        _ => (),
    }
    for c in &n.children {
        if !c.p.hidden {
            out.push('\n');
            write_node(c, out, false, p.grid.is_some())
        }
    }
    if !n.children.is_empty() {
        out.push('\n')
    }
    write!(out, "</{tag}>").unwrap();
}
// Parse the path subset Fernfold writes. Do not guess at foreign transforms or
// silently drop an unsupported SVG from a user's imported HTML file.
fn read_svg(el: dom_query::NodeRef<'_>, x: f32, y: f32) -> Result<Node> {
    let attr = |k: &str| el.attr(k).map(|v| v.to_string()).unwrap_or_default();
    let w = attr("width").parse::<f32>()?;
    let h = attr("height").parse::<f32>()?;
    if !(1.0..=100000.).contains(&w) || !(1.0..=100000.).contains(&h) {
        return Err("Invalid SVG bounds".into());
    }
    let mut nodes = el.children().into_iter().filter(|n| n.is_element());
    let child = nodes.next().ok_or("Empty SVG")?;
    if nodes.next().is_some() || child.attr("transform").is_some() {
        return Err("Use the compatibility editor for complex imported SVG".into());
    }
    let unsupported="Use an untransformed Fernfold SVG with solid paints and a matching viewBox, or open the original in Compatibility.";
    if el.attr("transform").is_some()
        || el
            .attr("viewBox")
            .is_some_and(|v| v.as_ref() != format!("0 0 {w} {h}"))
        || [
            "opacity",
            "filter",
            "mask",
            "clip-path",
            "stroke-dasharray",
            "fill-opacity",
            "stroke-opacity",
        ]
        .iter()
        .any(|key| child.attr(key).is_some() || el.attr(key).is_some())
    {
        return Err(unsupported.into());
    }
    let mut n = Node::new(Box, rect(x, y, w, h), &attr("aria-label"));
    let prop = |k: &str| child.attr(k).map(|v| v.to_string()).unwrap_or_default();
    let paint = |k: &str| crate::styles::color(&prop(k).to_ascii_lowercase());
    if (prop("fill") != "none" && paint("fill").is_none())
        || (!matches!(prop("stroke").as_str(), "" | "none") && paint("stroke").is_none())
    {
        return Err(unsupported.into());
    }
    n.p.fill = paint("fill");
    n.p.border = paint("stroke").is_some();
    let normalized = |x: f32, y: f32| -> Result<Point> {
        if !(-0.001..=w + 0.001).contains(&x) || !(-0.001..=h + 0.001).contains(&y) {
            return Err("Keep all SVG points and handles inside the viewBox.".into());
        }
        Ok(((x / w).clamp(0., 1.), (y / h).clamp(0., 1.)))
    };
    match child.node_name().as_deref() {
        Some("ellipse") => {
            for (key, value) in [
                ("cx", w / 2.),
                ("cy", h / 2.),
                ("rx", w / 2.),
                ("ry", h / 2.),
            ] {
                if prop(key).parse::<f32>()? != value {
                    return Err(unsupported.into());
                }
            }
            n.p.kind = Ellipse;
        }
        Some("polygon") => {
            for pair in prop("points").split_whitespace() {
                let (x, y) = pair.split_once(',').ok_or("Expected coordinate pair")?;
                n.p.polygon.push(normalized(x.parse()?, y.parse()?)?)
            }
        }
        Some("path") => {
            let d = prop("d");
            let mut it = d.split_whitespace();
            if it.next() != Some("M") {
                return Err("Expected a path beginning with M".into());
            }
            let mut number =
                || -> Result<f32> { Ok(it.next().ok_or("Missing SVG coordinate")?.parse()?) };
            let first = (number()?, number()?);
            match it.next() {
                Some("C") => {
                    n.p.kind = Ink;
                    n.p.ink = paint("stroke").unwrap_or(INK);
                    n.p.border = false;
                    n.p.font = prop("stroke-width").parse()?;
                    n.p.polygon.push(normalized(first.0, first.1)?);
                    loop {
                        let mut pair = || -> Result<Point> {
                            let a = it.next().ok_or("Missing X coordinate")?.parse()?;
                            let b = it.next().ok_or("Missing Y coordinate")?.parse()?;
                            normalized(a, b)
                        };
                        n.p.controls.push([pair()?, pair()?]);
                        n.p.polygon.push(pair()?);
                        match it.next() {
                            Some("C") => continue,
                            Some("Z") if n.p.fill.is_some() && it.next().is_none() => break,
                            None if n.p.fill.is_none() => break,
                            _ => return Err("Unexpected SVG command".into()),
                        }
                    }
                }
                Some("H") => {
                    let mut radii = vec![];
                    while let Some(token) = it.next() {
                        if token == "A" {
                            radii.push(it.next().ok_or("Missing arc radius")?.parse::<f32>()?)
                        }
                    }
                    if radii.len() != 4 {
                        return Err("Unsupported SVG outline".into());
                    }
                    n.p.corners = [radii[3], radii[0], radii[1], radii[2]];
                }
                _ => return Err("Use the compatibility editor for other SVG commands".into()),
            }
        }
        _ => return Err("Unsupported SVG element".into()),
    }
    if n.p.kind != Ink
        && (n.p.border && paint("stroke") != Some(0xcedbd5) || child.attr("stroke-width").is_some())
    {
        return Err(unsupported.into());
    }
    if n.p.kind == Ink && paint("stroke").is_none() {
        return Err(unsupported.into());
    }
    if child.node_name().as_deref() == Some("path")
        && n.p.kind == Box
        && !svg(&n.p, true, false).contains(&format!(" d=\"{}\"", prop("d")))
    {
        return Err("Unsupported rectangle path. Use the Fernfold four-corner path or the compatibility editor.".into());
    }
    Ok(n)
}
fn from_html(s: &str) -> Result<Node> {
    fn read(
        el: dom_query::NodeRef<'_>,
        depth: usize,
        count: &mut usize,
        y: f32,
        width: f32,
    ) -> Result<Node> {
        *count += 1;
        if depth > 32 || *count > 20001 {
            return Err("Design is too complex".into());
        }
        let tag = el.node_name().ok_or("Missing tag")?;
        let attr = |k: &str| el.attr(k).map(|v| v.to_string()).unwrap_or_default();
        let style = attr("style");
        let css = |key: &str| {
            style
                .split(';')
                .filter_map(|v| v.split_once(':'))
                .find(|(k, _)| k.trim() == key)
                .map(|(_, v)| v.trim().trim_end_matches("!important").trim())
                .unwrap_or("")
        };
        let num = |k: &str, or: f32| css(k).trim_end_matches("px").parse::<f32>().unwrap_or(or);
        let color = |k: &str| crate::styles::color(css(k));
        if tag.as_ref() == "svg" {
            return read_svg(el, num("left", 0.), num("top", 0.));
        }
        let children = el.children();
        if css("container-type") == "inline-size" {
            let inner = children
                .iter()
                .filter(|c| c.is_element())
                .collect::<Vec<_>>();
            if inner.len() != 1 || inner[0].node_name().as_deref() != Some("section") {
                return Err("Scale to fit requires one section".into());
            }
            let mut group = read(*inner[0], depth + 1, count, 0., width)?;
            let (w, h) = (group.p.r.w, group.p.r.h);
            if css("aspect-ratio") != format!("{w}/{h}")
                || !inner[0]
                    .attr("style")
                    .is_some_and(|v| v.contains(&format!("transform:scale(calc(100cqw / {w}px))")))
            {
                return Err("Scale group dimensions do not match its authored section".into());
            }
            group.p.scale_group = true;
            return Ok(group);
        }
        let nested = children
            .iter()
            .find(|c| c.node_name().as_deref() == Some("input"));
        let kind = match tag.as_ref() {
            "input" => match attr("type").as_str() {
                "radio" => Radio,
                "checkbox" => Check,
                _ => Input,
            },
            "select" => Select,
            "label" if nested.is_some_and(|n| n.attr("type").as_deref() == Some("checkbox")) => {
                Check
            }
            "label" if nested.is_some_and(|n| n.attr("type").as_deref() == Some("radio")) => Radio,
            "button" | "a" => Button,
            "html" | "body" | "section" | "main" | "form" | "article" | "header" | "aside"
            | "nav" | "footer" => Section,
            _ if css("display") == "grid" || children.iter().any(|n| n.is_element()) => Section,
            _ => Text,
        };
        let mut label = if kind == Select {
            children
                .iter()
                .filter(|c| c.node_name().as_deref() == Some("option"))
                .map(|c| c.text().to_string())
                .collect::<Vec<_>>()
                .join("|")
        } else if kind == Section {
            attr("aria-label")
        } else if kind == Input {
            attr("placeholder")
        } else if kind == Text && matches!(css("white-space"), "pre-wrap" | "pre") {
            el.text().to_string()
        } else if kind == Text {
            el.text()
                .split_ascii_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            el.text().trim().to_string()
        };
        if label.is_empty() && kind == Section {
            label = kind.label().into()
        }
        let mut n = {
            let mut n = Node::new(
                kind,
                rect(
                    num("left", if css("width") == "100%" { 0. } else { 12. }),
                    num("top", y),
                    num("width", num("max-width", width.max(16.))),
                    num(
                        "height",
                        if kind == Text && css("white-space") != "pre" {
                            num("min-height", 1.)
                        } else {
                            44.
                        },
                    ),
                ),
                &label,
            );
            if kind == Button {
                let link = attr("href");
                if link_ok(&link) {
                    n.p.binding = link
                }
            }
            if matches!(kind, Input | Select | Check | Radio) {
                n.p.binding = nested
                    .and_then(|c| c.attr("name"))
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| attr("name"))
            }
            if kind == Section {
                // Browser sections have no default paint or outline.
                n.p.border = false;
                if tag.as_ref() != "body" {
                    n.p.fill = None;
                }
            }
            n.p.fill = color("background").or(n.p.fill);
            n.p.ink = color("color").unwrap_or(n.p.ink);
            n.p.font = num("font-size", if tag.as_ref() == "h1" { 34. } else { 16. });
            n.p.corners = [num("border-radius", 0.); 4];
            if kind == Section && !css("grid-template-columns").is_empty() {
                n.p.grid = crate::layout::Grid::parse(
                    css("grid-template-columns"),
                    css("gap"),
                    css("padding"),
                );
                if n.p.grid.is_none() {
                    return Err("Use repeat(auto-fit, minmax(min(100%, 280px), 1fr)), a uniform pixel gap and pixel padding".into());
                }
            }
            n.p.hidden = css("display") == "none";
            if css("background") == "transparent" {
                n.p.fill = None
            }
            if css("border") == "none" || css("border") == "0" {
                n.p.border = false;
            }
            if !css("box-shadow").is_empty() {
                n.p.border = css("box-shadow") != "none"
            }
            if !css("font-weight").is_empty() {
                n.p.strong = matches!(css("font-weight"), "bold" | "700")
            }
            if kind == Text && css("white-space") != "pre" {
                let mut para = crate::typography::Paragraph::new(n.p.font);
                para.align = match css("text-align") {
                    "center" => 1,
                    "right" | "end" => 2,
                    _ => 0,
                };
                if !css("line-height").is_empty() && css("line-height") != "normal" {
                    para.leading = if css("line-height").ends_with("px") {
                        num("line-height", para.leading)
                    } else {
                        num("line-height", 1.4) * n.p.font
                    };
                }
                n.p.paragraph = Some(para);
            }
            let radii = css("border-radius")
                .split_whitespace()
                .filter_map(|v| v.trim_end_matches("px").parse::<f32>().ok())
                .collect::<Vec<_>>();
            n.p.corners = match radii.as_slice() {
                [a, b] => [*a, *b, *a, *b],
                [a, b, c] => [*a, *b, *c, *b],
                [a, b, c, d] => [*a, *b, *c, *d],
                _ => n.p.corners,
            };
            if let Some(poly) = css("clip-path")
                .strip_prefix("polygon(evenodd,")
                .and_then(|v| v.strip_suffix(')'))
            {
                for pair in poly.split(',') {
                    let (x, y) = pair.split_once(' ').ok_or("Incomplete polygon")?;
                    n.p.polygon.push((
                        x.trim_end_matches('%').parse::<f32>()? / 100.,
                        y.trim_end_matches('%').parse::<f32>()? / 100.,
                    ));
                }
            }
            n
        };
        if n.p.kind == Section {
            let mut next = 12.;
            for c in children {
                if c.is_text() {
                    let value = c.text();
                    let text = value.trim();
                    if !text.is_empty() {
                        n.children.push(Node::new(
                            Text,
                            rect(12., next, (n.p.r.w - 24.).max(10.), 32.),
                            text,
                        ));
                        next += 38.
                    }
                    continue;
                }
                if !c.is_element()
                    || matches!(
                        c.node_name().as_deref(),
                        Some(
                            "script"
                                | "style"
                                | "noscript"
                                | "iframe"
                                | "template"
                                | "object"
                                | "link"
                                | "meta"
                                | "img"
                                | "video"
                                | "audio"
                        )
                    )
                {
                    continue;
                }
                let mut child = read(c, depth + 1, count, next, n.p.r.w - 24.)?;
                if n.p.grid.is_some()
                    && child.p.kind == Section
                    && child.p.grid.is_none()
                    && !c.attr("style").is_some_and(|s| s.contains("width:100%;"))
                {
                    child.p.scale_group = true;
                }
                if n.p.grid.is_none() {
                    child.reflow(f32::INFINITY);
                }
                next = next.max(child.frame().y + child.frame().h + 10.);
                n.children.push(child)
            }
            if css("height").is_empty() || css("height") == "auto" {
                n.p.r.h = next.max(60.)
            }
        }
        Ok(n)
    }
    let doc = dom_query::Document::from(s);
    crate::styles::apply(&doc)?;
    let native = doc.select("body > main[style]:only-child");
    if let Some(el) = native.nodes().first() {
        let mut root = read(*el, 0, &mut 0, 0., 1200.)?;
        root.p.r.x = 0.;
        root.p.r.y = 0.;
        return Ok(root);
    }
    let body = doc.select("body");
    let mut n = read(
        *body.nodes().first().ok_or("No HTML body")?,
        0,
        &mut 0,
        0.,
        1200.,
    )?;
    n.p.r.x = 0.;
    n.p.r.y = 0.;
    n.p.r.h = n.p.r.h.max(780.);
    n.p.corners = [0.; 4];
    n.p.border = false;
    Ok(n)
}
fn android(s: &str) -> Result<Node> {
    let doc = roxmltree::Document::parse(s)?;
    if !doc.root_element().has_tag_name("hierarchy") {
        return Err("Expected Android hierarchy XML".into());
    }
    fn bounds(n: roxmltree::Node) -> Option<[f32; 4]> {
        let a = n
            .attribute("bounds")?
            .split(['[', ']', ','])
            .filter(|v| !v.is_empty())
            .map(str::parse)
            .collect::<std::result::Result<Vec<f32>, _>>()
            .ok()?;
        a.try_into().ok()
    }
    fn add(n: roxmltree::Node, p: &mut Node, origin: Point, scale: f32, depth: usize) {
        if depth > 30 || n.attribute("visible-to-user") == Some("false") {
            return;
        }
        let Some([x, y, r, b]) = bounds(n) else {
            return;
        };
        if r <= x || b <= y {
            return;
        }
        let k = if n.children().any(|n| n.is_element()) {
            Section
        } else {
            match n
                .attribute("class")
                .unwrap_or("")
                .rsplit('.')
                .next()
                .unwrap()
            {
                "Button" => Button,
                "EditText" => Input,
                "CheckBox" | "Switch" => Check,
                "RadioButton" => Radio,
                _ => Text,
            }
        };
        let label = if n.attribute("password") == Some("true") {
            "Password"
        } else {
            n.attribute("text")
                .filter(|t| !t.is_empty())
                .or_else(|| n.attribute("content-desc"))
                .unwrap_or(k.label())
        };
        let mut c = Node::new(
            k,
            rect(
                (x - origin.0) * scale,
                (y - origin.1) * scale,
                ((r - x) * scale).max(1.),
                ((b - y) * scale).max(1.),
            ),
            label,
        );
        if k == Section {
            c.p.fill = None;
            c.p.border = false;
            c.p.corners = [0.; 4]
        }
        for child in n.children().filter(|c| c.is_element()) {
            add(child, &mut c, (x, y), scale, depth + 1)
        }
        p.children.push(c)
    }
    let mut w = 0f32;
    let mut h = 0f32;
    for v in doc.descendants().filter_map(bounds) {
        w = w.max(v[2]);
        h = h.max(v[3])
    }
    if w <= 0. || h <= 0. {
        return Err("No Android bounds".into());
    }
    let scale = if w > h { 800. } else { 390. } / w;
    let mut root = blank();
    root.p.r = rect(0., 0., w * scale, h * scale);
    for n in doc.root_element().children().filter(|n| n.is_element()) {
        add(n, &mut root, (0., 0.), scale, 0)
    }
    Ok(root)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let mut n = example();
        n.children[1].p.label = "<test & \"'.>".into();
        n.children[4].p.polygon = vec![(0., 0.), (1., 0.), (0.5, 1.)];
        assert_eq!(page(&from_html(&page(&n)).unwrap()), page(&n));
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("smoke.fern");
        save(&p, &n).unwrap();
        assert_eq!(open(&p).unwrap(), n)
    }
    #[test]
    fn web_output_contract() {
        let mut n = blank();
        let mut btn = Node::new(Button, rect(40., 40., 180., 50.), "Start <again>");
        btn.p.binding = "javascript:void(0)".into();
        n.children.push(btn);
        let masked = page(&n);
        assert!(!masked.contains("javascript:"));
        assert!(masked.contains("&lt;again&gt;"));
        assert!(!checks(&n).is_empty());
        n.children[0].p.binding = "/start?a=1&b=2".into();
        let live = page(&n);
        assert!(live.contains("/start?a=1&amp;b=2"));
        assert!(!live.contains("data-fern"));
        n.children[0].p.hidden = true;
        assert!(!page(&n).contains("/start"));
    }
    #[test]
    fn imports() {
        let n =
            from_html("<main><button style='width:141px'>Go</button><script>bad()</script></main>")
                .unwrap();
        assert_eq!(n.children[0].children[0].p.r.w, 141.);
        assert!(!page(&n).contains("bad()"));
        let a=android("<hierarchy><node bounds='[0,0][780,1600]' class='EditText' password='true' text='PRIVATE'/></hierarchy>").unwrap();
        assert_eq!(a.p.r.w, 390.);
        assert!(!page(&a).contains("PRIVATE"))
    }
}

#[cfg(test)]
mod css_tests {
    use super::*;
    #[test]
    fn refuses_lossy_vectors() {
        for shape in [
            r#"<ellipse cx="20" cy="50" rx="15" ry="10" fill="red"/>"#,
            r#"<polygon points="0,0 101,1 2,2" fill="white"/>"#,
            r#"<polygon points="0,0 100,1 2,2" fill="url(#paint)"/>"#,
        ] {
            let s = format!(r#"<main><svg width="100" height="100">{shape}</svg></main>"#);
            assert!(from_html(&s).is_err());
        }
    }
    #[test]
    fn refuses_lossy_css() {
        for css in [
            "@media screen {p{color:blue}}",
            "a:hover{color:red}",
            "p{color:var(--ink)}",
            "p{background:linear-gradient(red,blue)}",
            "p{font-family:Missing}",
            "p{letter-spacing:2px}",
            "main{display:flex}",
            "main{display:grid;grid-template-columns:repeat(2,1fr)}",
            "p{width:42vw}",
            "/*",
        ] {
            let html = format!("<style>{css}</style><main><p>Test</p></main>");
            assert!(from_html(&html).is_err(), "{css}")
        }
        assert!(from_html("<link rel='stylesheet' href='local.css'><main></main>").is_err());
    }
    #[test]
    fn specificity_inheritance_and_inline() {
        let n=from_html("<style>main{font-size:20px;color:#def}p,.line{color:red}.line{color:blue}#first{color:green}main > p{font-weight:bold}</style><main><p class='line' id='first'>One</p><p style='color:white'>Two</p><p class='line'>Three</p><span>Four</span></main>").unwrap();
        assert_eq!(
            n.children.iter().map(|n| n.p.ink).collect::<Vec<_>>(),
            [0x8000, WHITE, 255, 0xddeeff]
        );
        assert!(n.children[0].p.strong);
        assert_eq!(n.children[2].p.font, 20.);
    }
}
