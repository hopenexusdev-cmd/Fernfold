//! Static CSS for design references. No resource fetches, scripting or browser.
//! Only the explicitly supported grammar reaches the scene importer.
use crate::formats::Result;
use dom_query::{Document, Matcher};
use std::collections::BTreeMap;

pub fn color(s: &str) -> Option<u32> {
    if let Some(hex) = s
        .strip_prefix('#')
        .filter(|v| v.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return match hex.len() {
            3 => Some(
                hex.bytes()
                    .fold(0, |n, c| (n << 8) + (c as char).to_digit(16).unwrap() * 17),
            ),
            6 => u32::from_str_radix(hex, 16).ok(),
            _ => None,
        };
    }
    if let Some(rgb) = s.strip_prefix("rgb(").and_then(|v| v.strip_suffix(')')) {
        let mut values = rgb.split(',').map(|v| v.trim().parse::<u8>().ok());
        let value = u32::from_be_bytes([0, values.next()??, values.next()??, values.next()??]);
        return values.next().is_none().then_some(value);
    }
    match s {
        "white" => Some(0xffffff),
        "black" => Some(0),
        "red" => Some(0xff0000),
        "blue" => Some(0xff),
        "green" => Some(0x008000),
        _ => None,
    }
}
fn strip_comments(mut css: &str) -> Result<String> {
    let mut out = String::new();
    while let Some((before, rest)) = css.split_once("/*") {
        out.push_str(before);
        css = rest
            .split_once("*/")
            .ok_or("Close the CSS comment with */")?
            .1;
    }
    out.push_str(css);
    Ok(out)
}
fn pixels(v: &str) -> bool {
    v == "0"
        || v.strip_suffix("px")
            .is_some_and(|n| n.parse::<f32>().is_ok_and(f32::is_finite))
}
fn supported(k: &str, v: &str) -> bool {
    match k {
        "color" => color(v).is_some(),
        "background" => color(v).is_some() || v == "transparent",
        "font-family" => matches!(
            v.replace([' ', '\'', '"'], "").as_str(),
            "segoeui" | "segoeui,sans-serif"
        ),
        "font-weight" => matches!(v, "normal" | "bold" | "400" | "700"),
        "line-height" => pixels(v) || v == "normal" || v.parse::<f32>().is_ok_and(f32::is_finite),
        "text-align" => matches!(v, "left" | "right" | "start" | "end" | "center"),
        "font-size" | "gap" | "left" | "top" | "min-height" => pixels(v),
        "width" | "max-width" => pixels(v) || v == "100%",
        "height" => pixels(v) || v == "auto",
        "display" => matches!(v, "block" | "none" | "flex" | "grid"),
        "position" => matches!(v, "relative" | "absolute"),
        "white-space" => matches!(v, "normal" | "pre" | "pre-wrap"),
        "overflow-wrap" => v == "anywhere",
        "overflow" => v == "hidden",
        "padding" => pixels(v) || v == "0 12px" || v.starts_with("min("),
        "grid-template-columns" => v.starts_with("repeat("),
        "border-radius" => {
            (1..=4).contains(&v.split_whitespace().count()) && v.split_whitespace().all(pixels)
        }
        "box-sizing" => v == "border-box",
        "margin" | "min-width" => matches!(v, "0" | "0px"),
        "text-decoration" | "border" => matches!(v, "none" | "0"),
        "box-shadow" => matches!(v, "none" | "inset 0 0 0 1px #cedbd5"),
        "align-self" | "align-content" => v == "start",
        "align-items" | "justify-content" => matches!(v, "center" | "start"),
        "clip-path" => v.starts_with("polygon(evenodd,") && v.ends_with(')'),
        "container-type" => v == "inline-size",
        "aspect-ratio" => v.contains('/'),
        "transform-origin" => v == "0 0",
        "transform" => v.starts_with("scale(calc(100cqw / ") && v.ends_with("px))"),
        _ => false,
    }
}
type Decl = (String, String, bool);
fn parse(css: &str) -> Result<Vec<Decl>> {
    let mut list = vec![];
    for part in css.split(';').map(str::trim).filter(|s| !s.is_empty()) {
        let (name, value) = part
            .split_once(':')
            .ok_or("Use CSS property: value pairs")?;
        let key = name.trim().to_ascii_lowercase();
        let lower = value.trim().to_ascii_lowercase();
        let important = lower.ends_with("!important");
        let v = lower.strip_suffix("!important").unwrap_or(&lower).trim();
        let mut add = |k: &str, val: &str| -> Result<()> {
            if !supported(k, val) {
                return Err(format!("Unsupported CSS ‘{k}: {}’. Use pixel lengths, solid colors, Segoe UI and auto-fit grids, or open the original in Compatibility.",val.chars().take(90).collect::<String>()).into());
            }
            list.push((k.into(), val.into(), important));
            Ok(())
        };
        match key.as_str() {
            "background-color" => add("background", v)?,
            "font" => {
                let (weight, tail) = v.split_once(' ').ok_or("Use font: 400 16px 'Segoe UI'")?;
                let (size, family) = tail
                    .trim()
                    .split_once(' ')
                    .ok_or("Specify Segoe UI after the font size")?;
                add("font-weight", weight)?;
                add("font-size", size)?;
                add("font-family", family.trim())?;
                add("line-height", "normal")?;
            }
            k => add(k, v)?,
        }
    }
    Ok(list)
}
type Rank = (usize, usize, usize, usize);
fn selector(s: &str) -> Result<(Matcher, Rank)> {
    if s.len() > 512
        || !s
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c.is_ascii_whitespace() || "#.>*_-".contains(c))
    {
        return Err(format!(
            "Use static tag, class, ID, child or descendant selectors instead of ‘{}’.",
            s.chars().take(70).collect::<String>()
        )
        .into());
    }
    let tags = s
        .split(|c: char| c.is_ascii_whitespace() || c == '>')
        .filter(|v| !v.is_empty() && !v.starts_with(['.', '#', '*']))
        .count();
    let rank = (0, s.matches('#').count(), s.matches('.').count(), tags);
    Ok((
        Matcher::new(s).map_err(|_| format!("Invalid CSS selector ‘{s}’"))?,
        rank,
    ))
}
pub fn apply(doc: &Document) -> Result<()> {
    if !doc
        .select("link[rel~=stylesheet],style[media],style[disabled]")
        .nodes()
        .is_empty()
    {
        return Err(
            "Inline external styles into an unconditional <style> block before opening.".into(),
        );
    }
    let mut rules = vec![];
    let mut work = 0;
    for block in doc.select("style").nodes() {
        let text = strip_comments(&block.text())?;
        let mut css = text.trim();
        while !css.is_empty() {
            if css.starts_with('@') {
                return Err("Remove CSS at-rules such as @media or @import. For responsive columns use an auto-fit grid.".into());
            }
            let (names, tail) = css.split_once('{').ok_or("Missing CSS opening brace")?;
            let (values, tail) = tail.split_once('}').ok_or("Missing CSS closing brace")?;
            let declarations = parse(values)?;
            for s in names.split(',') {
                work += 1 + values.len();
                if rules.len() >= 1024 || work > 2_000_000 {
                    return Err("Simplify this stylesheet before importing".into());
                }
                let (m, rank) = selector(s.trim())?;
                rules.push((m, rank, declarations.clone()));
            }
            css = tail.trim();
        }
    }
    let nodes = doc.select("*");
    if nodes.nodes().len() > 65000 || nodes.nodes().len() * rules.len() > 2_000_000 {
        return Err("Reduce the number of HTML elements or CSS selectors".into());
    }
    let mut remaining = 32_000_000usize;
    for el in nodes.nodes() {
        let mut props = BTreeMap::new();
        let mut merge = |rank: Rank, values: &[Decl]| -> Result<()> {
            for (k, v, important) in values {
                remaining = remaining
                    .checked_sub(k.len() + v.len())
                    .ok_or("Expanded CSS exceeds 32 MB")?;
                let priority = (*important, rank);
                if props.get(k).is_none_or(|(old, _)| priority >= *old) {
                    props.insert(k.clone(), (priority, v.clone()));
                }
            }
            Ok(())
        };
        for (m, rank, values) in &rules {
            if el.is_match(m) {
                merge(*rank, values)?
            }
        }
        if let Some(style) = el.attr("style") {
            merge((1, 0, 0, 0), &parse(&strip_comments(&style)?)?)?
        }
        if let Some(style) = el.parent().and_then(|parent| parent.attr("style")) {
            for (k, v) in style.split(';').filter_map(|d| d.split_once(':')) {
                if matches!(
                    k,
                    "font-weight"
                        | "font-size"
                        | "line-height"
                        | "text-align"
                        | "color"
                        | "font-family"
                ) {
                    remaining = remaining
                        .checked_sub(k.len() + v.len())
                        .ok_or("Inherited CSS exceeds 32 MB")?;
                    props
                        .entry(k.into())
                        .or_insert(((false, (0, 0, 0, 0)), v.into()));
                }
            }
        }
        let get = |k: &str| props.get(k).map_or("", |(_, v)| v.as_str());
        if !matches!(get("padding"), "" | "0" | "0px")
            && get("display") != "grid"
            && !(get("padding") == "0 12px"
                && matches!(el.node_name().as_deref(), Some("input" | "select")))
        {
            return Err("Use uniform padding on Auto grid sections. In free sections, set top and left on the children.".into());
        }
        if !get("aspect-ratio").is_empty() && get("container-type") != "inline-size" {
            return Err("Use an explicit width and height for free sections and Scale to fit for responsive sizing.".into());
        }
        if !get("grid-template-columns").is_empty() && get("display") != "grid" {
            return Err("Set display: grid on elements with grid-template-columns.".into());
        }
        if get("display") == "grid" && get("grid-template-columns").is_empty() {
            return Err("Set grid-template-columns to an auto-fit track list.".into());
        }
        if get("display") == "flex"
            && el.children().iter().any(|c| c.is_element())
            && el.node_name().as_deref() != Some("label")
            && el.node_name().as_deref() != Some("select")
        {
            return Err(
                "Use auto-fit grid or absolute positioning for groups instead of flexbox.".into(),
            );
        }
        if !get("transform").is_empty()
            && !el
                .parent()
                .and_then(|v| v.attr("style"))
                .is_some_and(|v| v.contains("container-type:inline-size"))
        {
            return Err("Only Scale to fit sections support transforms.".into());
        }
        if !props.is_empty() {
            let mut style = String::new();
            for (name, (_, value)) in props {
                style.push_str(&name);
                style.push(':');
                style.push_str(&value);
                style.push(';');
            }
            el.set_attr("style", &style);
        }
    }
    Ok(())
}
