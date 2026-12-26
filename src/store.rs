use rusqlite::{Connection, Result};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::*};

fn crypt(data: &[u8], encrypt: bool) -> Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len() as _,
        pbData: data.as_ptr() as _,
    };
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        let ok = if encrypt {
            CryptProtectData(&input, null(), null(), null(), null(), 1, &mut out)
        } else {
            CryptUnprotectData(&input, null_mut(), null(), null(), null(), 1, &mut out)
        };
        if ok == 0 {
            return Err(rusqlite::Error::ToSqlConversionFailure(Box::new(
                std::io::Error::last_os_error(),
            )));
        }
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData.cast());
        Ok(bytes)
    }
}
use crate::smart::Clip;
use std::collections::HashMap;
#[derive(Default, Clone)]
pub struct Details {
    pub group: String,
    pub alias: String,
    pub ocr: String,
}
impl Details {
    fn seal(&self) -> Result<Vec<u8>> {
        crypt(
            &serde_json::to_vec(&[&self.group, &self.alias, &self.ocr]).unwrap(),
            true,
        )
    }
}
pub struct Store {
    pub current: Option<i64>,
    pub details: HashMap<i64, Details>,
    pub media: HashMap<i64, (u32, Vec<u8>)>,
    pub queue: Vec<i64>,
    pub pending: Option<(usize, i64)>,
    db: Connection,
    pub rows: Vec<(i64, String, bool)>,
}
impl Store {
    pub fn secret(&self, k: &str) -> Result<String> {
        use rusqlite::OptionalExtension;
        let sealed: Option<Vec<u8>> = self
            .db
            .query_row("SELECT body FROM ai WHERE key=?", [k], |r| r.get(0))
            .optional()?;
        match sealed {
            Some(b) => {
                String::from_utf8(crypt(&b, false)?).map_err(|_| rusqlite::Error::InvalidQuery)
            }
            None => Ok(String::new()),
        }
    }
    pub fn secrets(&mut self, items: &[(&str, &str)]) -> Result<()> {
        let tx = self.db.transaction()?;
        for (k, v) in items {
            if v.is_empty() {
                tx.execute("DELETE FROM ai WHERE key=?", [k])?;
            } else {
                tx.execute(
                    "INSERT OR REPLACE INTO ai VALUES(?,?)",
                    (*k, crypt(v.as_bytes(), true)?),
                )?;
            }
        }
        tx.commit()
    }
    pub fn open(db: Connection) -> Result<Self> {
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS ai(key TEXT PRIMARY KEY,body BLOB NOT NULL);",
        )?;
        db.execute_batch("PRAGMA secure_delete=ON; CREATE TABLE IF NOT EXISTS clips(id INTEGER PRIMARY KEY AUTOINCREMENT,data BLOB NOT NULL,pin INTEGER DEFAULT 0);")?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS media(id INTEGER PRIMARY KEY,fmt INTEGER NOT NULL,payload BLOB NOT NULL,thumb BLOB);
 CREATE TRIGGER IF NOT EXISTS media_delete AFTER DELETE ON clips BEGIN DELETE FROM media WHERE id=OLD.id; END;
 CREATE TABLE IF NOT EXISTS options(key TEXT PRIMARY KEY,value INTEGER NOT NULL);")?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS details(id INTEGER PRIMARY KEY,body BLOB NOT NULL);
 CREATE TRIGGER IF NOT EXISTS details_delete AFTER DELETE ON clips BEGIN DELETE FROM details WHERE id=OLD.id; END;")?;
        let mut details = HashMap::new();
        for row in db
            .prepare("SELECT id,body FROM details")?
            .query_map([], |r| Ok((r.get(0)?, r.get::<_, Vec<u8>>(1)?)))?
        {
            let (id, bytes) = row?;
            let [group, alias, ocr]: [String; 3] = serde_json::from_slice(&crypt(&bytes, false)?)
                .map_err(|_| rusqlite::Error::InvalidQuery)?;
            details.insert(id, Details { group, alias, ocr });
        }
        let mut media = HashMap::new();
        for item in db
            .prepare("SELECT id,fmt,thumb FROM media")?
            .query_map([], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get::<_, Option<Vec<u8>>>(2)?))
            })?
        {
            let (id, fmt, thumb) = item?;
            media.insert(
                id,
                (
                    fmt,
                    thumb
                        .map(|t| crypt(&t, false))
                        .transpose()?
                        .unwrap_or_default(),
                ),
            );
        }
        let mut rows = vec![];
        for r in db
            .prepare("SELECT id,data,pin FROM clips ORDER BY id DESC")?
            .query_map([], |r| Ok((r.get(0)?, r.get::<_, Vec<u8>>(1)?, r.get(2)?)))?
        {
            let (id, data, p) = r?;
            rows.push((
                id,
                String::from_utf8_lossy(&crypt(&data, false)?).into_owned(),
                p,
            ));
        }
        Ok(Self {
            current: None,
            details,
            db,
            rows,
            media,
            queue: vec![],
            pending: None,
        })
    }
    pub fn label(&mut self, id: i64, d: Details) -> Result<()> {
        if !self.rows.iter().any(|r| r.0 == id) {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT OR REPLACE INTO details VALUES(?,?)",
            (id, d.seal()?),
        )?;
        if !d.alias.is_empty() {
            tx.execute("UPDATE clips SET pin=1 WHERE id=?", [id])?;
        }
        tx.commit()?;
        if !d.alias.is_empty()
            && let Some(row) = self.rows.iter_mut().find(|r| r.0 == id)
        {
            row.2 = true;
        }
        self.details.insert(id, d);
        Ok(())
    }
    pub fn matches(&self, id: i64, text: &str, q: &str) -> bool {
        use crate::productivity::fold;
        if q.is_empty() {
            return true;
        }
        let d = self.details.get(&id);
        if let Some(alias) = q.strip_prefix(';') {
            return d.is_some_and(|d| !d.alias.is_empty() && fold(&d.alias).starts_with(alias));
        }
        if let Some(group) = q.strip_prefix('#')
            && d.is_some_and(|d| !d.group.is_empty() && fold(&d.group).starts_with(group))
        {
            return true;
        }
        fold(text).contains(q)
            || d.is_some_and(|d| fold(&d.group).contains(q) || fold(&d.ocr).contains(q))
    }
    pub fn incoming(&mut self, mut clip: Clip) -> Result<()> {
        let kind = match clip.format {
            13 => crate::smart::kind(&clip.text),
            15 => "Files",
            _ => "Image",
        };
        if kind == "URL"
            && self.option("auto_clean", 0) == 1
            && let Some(clean) = crate::smart::transform(&clip.text, "clean")
        {
            clip.text = clean;
        }
        if kind == "JSON"
            && self.option("auto_json", 0) == 1
            && let Some(json) = crate::smart::transform(&clip.text, "pretty")
        {
            clip.text = json;
        }
        self.capture(clip)?;
        let id = self.rows[0].0;
        if self.option("auto_group", 0) == 1
            && kind != "Text"
            && self.details.get(&id).is_none_or(|d| d.group.is_empty())
        {
            let mut d = self.details.get(&id).cloned().unwrap_or_default();
            d.group = kind.into();
            self.label(id, d)?;
        }
        Ok(())
    }
    pub fn option(&self, key: &str, default: i32) -> i32 {
        self.db
            .query_row("SELECT value FROM options WHERE key=?", [key], |r| r.get(0))
            .unwrap_or(default)
    }
    pub fn save(&self, key: &str, v: i32) -> Result<()> {
        self.db
            .execute("INSERT OR REPLACE INTO options VALUES(?,?)", (key, v))?;
        Ok(())
    }
    pub fn payload(&self, id: i64) -> Result<Vec<u8>> {
        let data: Vec<u8> =
            self.db
                .query_row("SELECT payload FROM media WHERE id=?", [id], |r| r.get(0))?;
        crypt(&data, false)
    }
    pub fn finish_paste(&mut self, ok: bool) {
        if let Some((i, id)) = self.pending.take()
            && ok
            && self.queue.get(i) == Some(&id)
        {
            self.queue.remove(i);
        }
    }
    pub fn tidy(&mut self) {
        let ids: std::collections::HashSet<_> = self.rows.iter().map(|r| r.0).collect();
        self.details.retain(|id, _| ids.contains(id));
        self.media.retain(|id, _| ids.contains(id));
        self.queue.retain(|id| ids.contains(id));
    }
    #[cfg(any(test, feature = "preview"))]
    pub fn add(&mut self, s: String) -> Result<()> {
        self.capture(s.into())
    }
    pub fn capture(&mut self, clip: Clip) -> Result<()> {
        let Clip {
            text: s,
            format,
            bytes,
            thumb,
        } = clip;
        let old = self.rows.iter().find(|r| {
            r.1 == s
                && self.media.get(&r.0).map_or(13, |m| m.0) == format
                && (format == 13
                    || self.media.get(&r.0).is_some_and(|m| m.1 == thumb)
                        && self.payload(r.0).is_ok_and(|b| b == bytes))
        });
        let old_id = old.map(|r| r.0);
        if old_id.is_some() && old_id == self.rows.first().map(|r| r.0) {
            return Ok(());
        }
        let pin = old.is_some_and(|r| r.2);
        let tx = self.db.transaction()?;
        if let Some(r) = old {
            tx.execute("DELETE FROM clips WHERE id=?", [r.0])?;
        }
        tx.execute(
            "INSERT INTO clips(data,pin) VALUES(?,?)",
            rusqlite::params![crypt(s.as_bytes(), true)?, pin],
        )?;
        let id = tx.last_insert_rowid();
        if let Some(d) = old_id.and_then(|id| self.details.get(&id)) {
            tx.execute("INSERT INTO details VALUES(?,?)", (id, d.seal()?))?;
        }
        if format != 13 {
            let t = if thumb.is_empty() {
                None
            } else {
                Some(crypt(&thumb, true)?)
            };
            tx.execute(
                "INSERT INTO media VALUES(?,?,?,?)",
                rusqlite::params![id, format, crypt(&bytes, true)?, t],
            )?;
        }
        tx.execute("DELETE FROM clips WHERE id IN(SELECT id FROM clips WHERE pin=0 ORDER BY id DESC LIMIT -1 OFFSET 500)",[])?;
        tx.commit()?;
        if format != 13 {
            self.media.insert(id, (format, thumb));
        }
        if let Some(d) = old_id.and_then(|id| self.details.remove(&id)) {
            self.details.insert(id, d);
        }
        for q in &mut self.queue {
            if Some(*q) == old_id {
                *q = id;
            }
        }
        if self.current.is_some() && self.current == old_id {
            self.current = Some(id);
        }
        self.rows.retain(|r| Some(r.0) != old_id);
        self.rows.insert(0, (id, s, pin));
        let mut n = 0;
        self.rows.retain(|r| {
            r.2 || {
                n += 1;
                n <= 500
            }
        });
        self.tidy();
        Ok(())
    }
    pub fn edit(&mut self, id: i64, action: &str) -> Result<()> {
        match action {
            "clear" => {
                self.db.execute("DELETE FROM clips WHERE pin=0", [])?;
                self.rows.retain(|r| r.2);
            }
            "pin" => {
                let Some(pos) = self.rows.iter().position(|r| r.0 == id) else {
                    return Ok(());
                };
                let unpin = self.rows[pos].2;
                let tx = self.db.transaction()?;
                tx.execute("UPDATE clips SET pin=NOT pin WHERE id=?", [id])?;
                let evict = if unpin && self.rows.iter().filter(|r| !r.2).count() >= 500 {
                    self.rows.iter().rfind(|r| !r.2).map(|r| r.0)
                } else {
                    None
                };
                if let Some(old) = evict {
                    tx.execute("DELETE FROM clips WHERE id=?", [old])?;
                }
                tx.commit()?;
                self.rows[pos].2 = !unpin;
                if let Some(old) = evict {
                    self.rows.retain(|r| r.0 != old);
                }
            }
            "delete" => {
                self.db.execute("DELETE FROM clips WHERE id=?", [id])?;
                self.rows.retain(|r| r.0 != id);
            }
            _ => return Ok(()),
        }
        self.tidy();
        Ok(())
    }
}
#[test]
fn roundtrip() -> Result<()> {
    let mut s = Store::open(Connection::open_in_memory()?)?;
    s.add("Xin chào".into())?;
    s.edit(1, "pin")?;
    s.add("two".into())?;
    s.add("Xin chào".into())?;
    assert_eq!(s.rows.len(), 2);
    s.edit(0, "clear")?;
    let mut s = Store::open(s.db)?;
    assert_eq!(s.rows, vec![(3, "Xin chào".into(), true)]);
    s.edit(3, "delete")?;
    assert!(s.rows.is_empty());
    Ok(())
}
#[test]
fn limit_and_encryption() -> Result<()> {
    let mut s = Store::open(Connection::open_in_memory()?)?;
    s.add("private-marker".into())?;
    let raw: Vec<u8> = s.db.query_row("SELECT data FROM clips", [], |r| r.get(0))?;
    assert!(!raw.windows(14).any(|w| w == b"private-marker"));
    s.edit(1, "pin")?;
    for i in 0..501 {
        s.add(format!("item{i}"))?;
    }
    assert_eq!(s.rows.len(), 501);
    assert!(!s.rows.iter().any(|r| r.1 == "item0"));
    s.edit(1, "pin")?;
    assert_eq!(s.rows.len(), 500);
    assert!(s.rows.iter().any(|r| r.0 == 1 && !r.2));
    assert_eq!(Store::open(s.db)?.rows, s.rows);
    Ok(())
}
#[test]
fn repeated_copy_preserves_id_and_pin() -> Result<()> {
    let mut s = Store::open(Connection::open_in_memory()?)?;
    s.add("first".into())?;
    s.edit(1, "pin")?;
    s.add("first".into())?;
    assert_eq!(s.rows, vec![(1, "first".into(), true)]);
    Ok(())
}

#[test]
fn upgrade_media_and_cleanup() -> Result<()> {
    let db = Connection::open_in_memory()?;
    db.execute_batch("CREATE TABLE clips(id INTEGER PRIMARY KEY AUTOINCREMENT,data BLOB NOT NULL,pin INTEGER DEFAULT 0)")?;
    db.execute(
        "INSERT INTO clips(data,pin) VALUES(?,1)",
        [crypt(b"original", true)?],
    )?;
    let mut s = Store::open(db)?;
    let c = crate::smart::files(&["C:\\demo.txt".into()]).unwrap();
    let bytes = c.bytes.clone();
    s.capture(c)?;
    s.save("images", 0)?;
    let mut s = Store::open(s.db)?;
    assert_eq!(s.option("images", 1), 0);
    assert_eq!(s.payload(2)?, bytes);
    assert_eq!(s.rows[1], (1, "original".into(), true));
    s.queue = vec![2, 1];
    s.pending = Some((0, 2));
    s.finish_paste(false);
    assert_eq!(s.queue, vec![2, 1]);
    s.pending = Some((0, 2));
    s.finish_paste(true);
    assert_eq!(s.queue, vec![1]);
    s.edit(0, "clear")?;
    assert!(s.payload(2).is_err());
    assert_eq!(s.rows.len(), 1);
    Ok(())
}
#[test]
fn png_roundtrip() -> Result<()> {
    let img = image::RgbaImage::from_pixel(32, 16, image::Rgba([50, 120, 200, 255]));
    let mut bytes = std::io::Cursor::new(vec![]);
    img.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    let bytes = bytes.into_inner();
    let mut s = Store::open(Connection::open_in_memory()?)?;
    s.capture(crate::smart::picture(bytes.clone(), true).unwrap())?;
    let s = Store::open(s.db)?;
    assert_eq!(s.media[&1].1.len(), 48 * 48 * 4);
    assert_eq!(s.payload(1)?, bytes);
    assert!(crate::smart::picture(vec![1, 2, 3], false).is_none());
    Ok(())
}
#[test]
fn rules_labels_and_search() -> Result<()> {
    let mut s = Store::open(Connection::open_in_memory()?)?;
    for op in ["auto_group", "auto_json", "auto_clean"] {
        s.save(op, 1)?;
    }
    s.incoming("https://example.org/?utm_source=a&k=1".to_string().into())?;
    assert_eq!(s.rows[0].1, "https://example.org/?k=1");
    assert_eq!(s.details[&1].group, "URL");
    s.incoming("{\"n\":1}".to_string().into())?;
    assert!(s.rows[0].1.contains('\n'));
    s.add("Lịch họp".into())?;
    s.label(
        3,
        Details {
            group: "Dự án".into(),
            alias: "lich".into(),
            ocr: "Thành phố".into(),
        },
    )?;
    s.add("another".into())?;
    s.add("Lịch họp".into())?;
    let mut s = Store::open(s.db)?;
    for q in [";lich", "#du an", "thanh pho", "lich hop"] {
        assert!(s.matches(5, "Lịch họp", q));
    }
    assert!(s.rows[0].2);
    assert!(!s.details.contains_key(&3));
    s.edit(5, "delete")?;
    assert!(!Store::open(s.db)?.details.contains_key(&5));
    Ok(())
}

#[test]
fn ai_secrets_roundtrip() -> Result<()> {
    let mut store = Store::open(Connection::open_in_memory()?)?;
    store.secrets(&[("key0", "fixture-private-value"), ("key1", "other")])?;
    let sealed: Vec<u8> = store
        .db
        .query_row("SELECT body FROM ai WHERE key='key0'", [], |r| r.get(0))?;
    assert!(!sealed.windows(7).any(|x| x == b"private"));
    let mut store = Store::open(store.db)?;
    assert_eq!(store.secret("key0")?, "fixture-private-value");
    store.secrets(&[("key0", "")])?;
    assert_eq!(store.secret("key0")?, "");
    assert_eq!(store.secret("key1")?, "other");
    Ok(())
}
