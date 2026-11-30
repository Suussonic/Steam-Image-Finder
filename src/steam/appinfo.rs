//! Lecture locale de `appcache/appinfo.vdf` (format binaire v41) pour retrouver
//! le nom et le type d'une application à partir de son ID, sans aucune requête réseau.

use anyhow::{Context, Result, bail};
use std::collections::HashMap;
use std::path::Path;

const MAGIC_V41: u32 = 0x0756_4429;
// infoState(4) + lastUpdated(4) + token(8) + sha1(20) + changeNumber(4) + binarySha1(20)
const ENTRY_HEADER_LEN: usize = 60;

#[derive(Default, Debug, Clone)]
pub struct AppMeta {
    pub name: Option<String>,
    pub kind: Option<String>,
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let slice = self.data.get(self.pos..self.pos.checked_add(n)?)?;
        self.pos += n;
        Some(slice)
    }

    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }

    fn cstr(&mut self) -> Option<String> {
        let rest = self.data.get(self.pos..)?;
        let len = rest.iter().position(|&b| b == 0)?;
        let s = String::from_utf8_lossy(&rest[..len]).into_owned();
        self.pos += len + 1;
        Some(s)
    }

    fn skip_wstr(&mut self) -> Option<()> {
        loop {
            if self.take(2)? == [0, 0] {
                return Some(());
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Level {
    Root,
    Common,
    Other,
}

fn read_object(
    cur: &mut Cursor,
    strings: &[String],
    level: Level,
    meta: &mut AppMeta,
) -> Option<()> {
    loop {
        let kind = cur.u8()?;
        if kind == 8 {
            return Some(());
        }
        let key = strings.get(cur.u32()? as usize)?.as_str();
        match kind {
            0 => {
                let next = if level == Level::Root && key == "common" {
                    Level::Common
                } else {
                    Level::Other
                };
                read_object(cur, strings, next, meta)?;
            }
            1 => {
                let value = cur.cstr()?;
                if level == Level::Common {
                    match key {
                        "name" => meta.name = Some(value),
                        "type" => meta.kind = Some(value),
                        _ => {}
                    }
                }
            }
            2 | 3 | 4 | 6 => {
                cur.take(4)?;
            }
            5 => cur.skip_wstr()?,
            7 | 0x0A => {
                cur.take(8)?;
            }
            _ => return None,
        }
    }
}

fn read_string_table(data: &[u8], offset: usize) -> Option<Vec<String>> {
    let mut cur = Cursor::new(data.get(offset..)?);
    let count = cur.u32()? as usize;
    let mut strings = Vec::with_capacity(count);
    for _ in 0..count {
        strings.push(cur.cstr()?);
    }
    Some(strings)
}

pub fn load(path: &Path) -> Result<HashMap<u32, AppMeta>> {
    let data = std::fs::read(path).with_context(|| format!("lecture de {}", path.display()))?;
    let mut head = Cursor::new(&data);
    let magic = head.u32().context("fichier tronqué")?;
    if magic != MAGIC_V41 {
        bail!("format appinfo.vdf non supporté (magic {magic:#x})");
    }
    head.take(4).context("fichier tronqué")?; // univers
    let table_offset = head.take(8).context("fichier tronqué")?;
    let table_offset = u64::from_le_bytes(table_offset.try_into()?) as usize;
    let strings = read_string_table(&data, table_offset).context("table de chaînes invalide")?;

    let mut apps = HashMap::new();
    loop {
        let (Some(app_id), Some(size)) = (head.u32(), head.u32()) else {
            break;
        };
        // L'ID 0 marque la fin de la liste des entrées.
        if app_id == 0 {
            break;
        }
        let Some(entry) = head.take(size as usize) else {
            break;
        };
        let Some(body) = entry.get(ENTRY_HEADER_LEN..) else {
            continue;
        };
        let mut cur = Cursor::new(body);
        let mut meta = AppMeta::default();
        if cur.u8() == Some(0) && cur.u32().is_some() {
            let _ = read_object(&mut cur, &strings, Level::Root, &mut meta);
        }
        apps.insert(app_id, meta);
    }
    Ok(apps)
}
