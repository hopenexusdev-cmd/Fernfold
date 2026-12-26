//! Line breaking in unzoomed CSS pixels. The transient cache belongs to a node,
//! never to the serialized page or its undo stack.
use crate::scene::Props;
use serde::{Deserialize, Serialize};
use windows::{core::w, Win32::Graphics::DirectWrite::*};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Paragraph {
    pub leading: f32,
    pub align: u8,
}
impl Paragraph {
    pub fn new(size: f32) -> Self {
        Self {
            leading: (size * 1.4).round(),
            align: 0,
        }
    }
    pub fn alignment(self) -> &'static str {
        ["left", "center", "right"][self.align as usize]
    }
}
#[derive(Debug, Default, Clone)]
pub struct Lines {
    width: f32,
    size: f32,
    bold: bool,
    source: String,
    pub rows: Vec<String>,
    pub failed: bool,
}
thread_local! {
    static FACTORY:Option<IDWriteFactory>=unsafe {DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).ok()};
}
impl Lines {
    pub fn heap_bytes(&self) -> usize {
        self.source.capacity()
            + self.rows.capacity() * size_of::<String>()
            + self.rows.iter().map(String::capacity).sum::<usize>()
    }
    pub fn resolve(&mut self, p: &Props, width: f32) -> usize {
        if (self.width, self.size, self.bold) != (width, p.font, p.strong) || self.source != p.label
        {
            self.width = width;
            self.size = p.font;
            self.bold = p.strong;
            self.source.clone_from(&p.label);
            let rows = FACTORY.with(|f| measure(f.as_ref()?, p, width).ok());
            self.failed = rows.is_none();
            self.rows = rows.unwrap_or_else(|| p.label.lines().map(String::from).collect());
        }
        self.rows.len()
    }
}
fn measure(factory: &IDWriteFactory, p: &Props, width: f32) -> windows::core::Result<Vec<String>> {
    let text = p.label.encode_utf16().collect::<Vec<_>>();
    if text.is_empty() {
        return Ok(vec![]);
    }
    let weight = if p.strong {
        DWRITE_FONT_WEIGHT_BOLD
    } else {
        DWRITE_FONT_WEIGHT_NORMAL
    };
    let mut rows = unsafe {
        let format = factory.CreateTextFormat(
            w!("Segoe UI"),
            None,
            weight,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            p.font,
            w!("en-US"),
        )?;
        format.SetWordWrapping(DWRITE_WORD_WRAPPING_EMERGENCY_BREAK)?;
        let layout = factory.CreateTextLayout(&text, &format, width.max(1.), 1e8)?;
        let mut metrics = DWRITE_TEXT_METRICS::default();
        layout.GetMetrics(&mut metrics)?;
        let mut rows = vec![DWRITE_LINE_METRICS::default(); metrics.lineCount as usize];
        let mut count = 0;
        layout.GetLineMetrics(Some(&mut rows), &mut count)?;
        rows.truncate(count as usize);
        rows
    };
    // A final newline ends a CSS line, it doesn't create another line box.
    if rows.last().is_some_and(|r| r.length == 0) {
        rows.pop();
    }
    let mut start = 0;
    Ok(rows
        .iter()
        .map(|line| {
            let end = start + line.length as usize;
            let s = String::from_utf16_lossy(&text[start..end - line.newlineLength as usize]);
            start = end;
            s
        })
        .collect())
}
