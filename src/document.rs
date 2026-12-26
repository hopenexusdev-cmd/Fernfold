use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, VecDeque},
    io::{Read, Write},
    path::Path,
};
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const LIMIT: usize = 48 * 1024 * 1024;
#[derive(Default, Serialize, Deserialize, Clone)]
pub struct Document {
    pub pages: BTreeMap<u8, String>,
    pub current: u8,
}
impl Document {
    pub fn validate(&self) -> Result<()> {
        if self.current > 19
            || self.pages.keys().any(|id| *id > 19)
            || self.pages.values().map(String::len).sum::<usize>() > LIMIT
        {
            return Err("Invalid page or document over 48 MiB".into());
        }
        Ok(())
    }
    pub fn save(&self, p: &Path) -> Result<()> {
        self.validate()?;
        let mut data = b"CANVAS01".to_vec();
        let mut z = ZlibEncoder::new(&mut data, Compression::fast());
        serde_json::to_writer(&mut z, self)?;
        z.finish()?;
        atomic(p, &data)
    }
    pub fn open(p: &Path) -> Result<Self> {
        let mut f = std::fs::File::open(p)?;
        let mut magic = [0; 8];
        f.read_exact(&mut magic)?;
        if &magic != b"CANVAS01" {
            return Err("Unsupported Canvas file".into());
        }
        let d: Self = serde_json::from_reader(ZlibDecoder::new(f).take((LIMIT * 2) as u64))?;
        d.validate()?;
        for page in d.pages.values() {
            let parsed: serde_json::Value = serde_json::from_str(page)?;
            if !parsed["html"].is_string() {
                return Err("Invalid screen".into());
            }
        }
        Ok(d)
    }
}
pub fn atomic(path: &Path, data: &[u8]) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().ok_or("No parent folder")?)?;
    tmp.write_all(data)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}
#[derive(Default)]
pub struct Editor {
    pub doc: Document,
    undo: VecDeque<(u8, Option<String>)>,
    redo: VecDeque<(u8, Option<String>)>,
}
impl Editor {
    pub fn edit(&mut self, id: u8, next: Option<String>) -> Result<()> {
        if id > 19 {
            return Err("Page not found".into());
        }
        if self.doc.pages.get(&id) == next.as_ref() {
            return Ok(());
        }
        if self
            .doc
            .pages
            .iter()
            .filter(|(k, _)| **k != id)
            .map(|(_, v)| v.len())
            .sum::<usize>()
            + next.as_ref().map_or(0, String::len)
            > LIMIT
        {
            return Err("Project too large".into());
        }
        let prev = self.swap(id, next);
        self.undo.push_back((id, prev));
        self.redo.clear();
        while self.undo.len() > 100
            || self
                .undo
                .iter()
                .filter_map(|(_, v)| v.as_ref())
                .map(String::len)
                .sum::<usize>()
                > LIMIT * 2
        {
            self.undo.pop_front();
        }
        Ok(())
    }
    fn swap(&mut self, id: u8, v: Option<String>) -> Option<String> {
        self.doc.current = id;
        match v {
            Some(s) => self.doc.pages.insert(id, s),
            None => self.doc.pages.remove(&id),
        }
    }
    pub fn step(&mut self, redo: bool) {
        let action = if redo {
            self.redo.pop_back()
        } else {
            self.undo.pop_back()
        };
        if let Some((id, v)) = action {
            let old = self.swap(id, v);
            if redo {
                self.undo.push_back((id, old))
            } else {
                self.redo.push_back((id, old))
            }
        }
    }
    pub fn flags(&self) -> [bool; 2] {
        [!self.undo.is_empty(), !self.redo.is_empty()]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn history() {
        let mut e = Editor::default();
        e.edit(1, Some("a".into())).unwrap();
        e.edit(2, Some("b".into())).unwrap();
        e.step(false);
        assert_eq!(e.doc.pages.len(), 1);
        e.step(true);
        assert_eq!(e.doc.pages[&2], "b");
        e.step(false);
        e.edit(1, None).unwrap();
        assert!(!e.flags()[1]);
        assert!(e.edit(30, None).is_err())
    }
    #[test]
    fn atomic_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("test.canvas");
        let mut d = Document::default();
        d.save(&p).unwrap();
        d.pages
            .insert(1, serde_json::json!({"html":"α<test>"}).to_string());
        d.save(&p).unwrap();
        assert_eq!(Document::open(&p).unwrap().pages, d.pages);
        std::fs::write(&p, "corrupt").unwrap();
        assert!(Document::open(&p).is_err())
    }
    #[test]
    fn bounded() {
        let mut e = Editor::default();
        for i in 0..120 {
            e.edit(0, Some(i.to_string())).unwrap()
        }
        assert_eq!(e.undo.len(), 100)
    }
}
