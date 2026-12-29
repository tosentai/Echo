use crate::{
    clipboard_formats::Clip, decode, encode, encryption::protect, now, sqlite::Db, Result,
};
use serde_json::{json, Value};
use std::collections::HashMap;
pub struct Store {
    pub db: Db,
    pub fts: bool,
    pub items: HashMap<String, Clip>,
    pub prefs: Value,
    pub folders: Value,
    pub snippets: Value,
    pub queue: Vec<String>,
    pub previous: String,
    pub done: usize,
    pub collect: bool,
    pub paused: bool,
    pub private: bool,
    pub undo: Option<(Clip, Vec<u8>)>,
    pub status: Value,
}
fn seal(bytes: &[u8]) -> Result<String> {
    Ok(encode(&protect(bytes, true)?))
}
fn read(row: &[String]) -> Result<Vec<u8>> {
    protect(&decode(&row[0])?, false)
}
fn write(db: &mut Db, id: &str, bytes: &[u8]) -> Result<()> {
    db.run(
        "INSERT OR REPLACE INTO vault VALUES(?,?)",
        &[id, &seal(bytes)?],
    )?;
    Ok(())
}
pub fn flag(v: &Value, key: &str, default: bool) -> bool {
    v[key].as_bool().unwrap_or(default)
}
pub fn num(v: &Value, key: &str, default: u64) -> u64 {
    v[key].as_u64().unwrap_or(default)
}
fn day(ms: u64) -> String {
    // Gregorian civil date from Unix days, UTC
    let z = (ms / 86400000) as i64 + 719468;
    let era = z / 146097;
    let d = z % 146097;
    let y = (d - d / 1460 + d / 36524 - d / 146096) / 365;
    let doy = d - (365 * y + y / 4 - y / 100);
    let m = (5 * doy + 2) / 153;
    format!(
        "{:04}-{:02}-{:02}",
        y + era * 400 + (m >= 10) as i64,
        if m < 10 { m + 3 } else { m - 9 },
        doy - (153 * m + 2) / 5 + 1
    )
}
pub(crate) fn index(db: &mut Db, c: &Clip, fts: bool, folders: &Value) -> Result<()> {
    let names = folders
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| c.folders.iter().any(|id| f["id"] == *id))
        .filter_map(|f| f["name"].as_str())
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    let tags = c.tags.join(" ").to_lowercase();
    let app = c.app.to_lowercase();
    let body = format!(
        "{} {} {} {} {} {}",
        c.text.to_lowercase(),
        app,
        c.kind,
        tags,
        names,
        day(c.time)
    );
    db.run(
        "INSERT OR REPLACE INTO docs VALUES(?,?,?,?,?,?,?,?,?,?,?,?)",
        &[
            &c.id,
            &c.kind,
            &app,
            &tags,
            &format!("|{}|", c.folders.join("|")),
            &names,
            &c.time.to_string(),
            &day(c.time),
            &(c.favorite as u8).to_string(),
            &(c.pinned as u8).to_string(),
            &c.uses.to_string(),
            &body,
        ],
    )?;
    if fts {
        db.run(
            "INSERT INTO ft(rowid,words) SELECT rowid,body FROM docs WHERE id=?",
            &[&c.id],
        )?;
    }
    Ok(())
}
impl Store {
    pub fn open(path: &str) -> Result<Self> {
        let mut db = Db::open(path)?;
        for sql in ["PRAGMA temp_store=MEMORY","PRAGMA secure_delete=ON","PRAGMA journal_mode=DELETE","PRAGMA busy_timeout=2000","CREATE TABLE IF NOT EXISTS vault(id TEXT PRIMARY KEY,data TEXT NOT NULL)","CREATE TEMP TABLE docs(id TEXT UNIQUE,kind TEXT,app TEXT,tags TEXT,folders TEXT,names TEXT,ts INTEGER,day TEXT,fav INTEGER,pin INTEGER,uses INTEGER,body TEXT)","CREATE INDEX temp.newest ON docs(pin DESC,ts DESC)","PRAGMA user_version=1"]{db.run(sql,&[])?;}
        let fts = db
            .run(
                "CREATE VIRTUAL TABLE temp.ft USING fts5(words,tokenize='trigram')",
                &[],
            )
            .is_ok();
        if fts {
            db.run("CREATE TEMP TRIGGER del AFTER DELETE ON docs BEGIN DELETE FROM ft WHERE rowid=old.rowid; END",&[])?;
            db.run("PRAGMA recursive_triggers=ON", &[])?;
        }
        let mut s = Self {
            db,
            fts,
            items: HashMap::new(),
            prefs: json!({}),
            folders: json!([]),
            snippets: json!([]),
            queue: vec![],
            previous: String::new(),
            done: 0,
            collect: false,
            paused: false,
            private: false,
            undo: None,
            status: json!({}),
        };
        for row in s.db.run("SELECT data FROM vault WHERE id='config'", &[])? {
            let v: Value = serde_json::from_slice(&read(&row)?).map_err(|_| "db")?;
            s.prefs = v["prefs"].clone();
            s.folders = v["folders"].clone();
            s.snippets = v["snippets"].clone();
        }
        s.paused = flag(&s.prefs, "paused", false);
        let ids = s.db.run("SELECT id FROM vault WHERE id LIKE 'c:%'", &[])?;
        s.db.transaction(|db| {
            for id in ids {
                let rows = db.run("SELECT data FROM vault WHERE id=?", &[&id[0]])?;
                let c: Clip = serde_json::from_slice(&read(&rows[0])?).map_err(|_| "db")?;
                index(db, &c, fts, &s.folders)?;
                s.items.insert(c.id.clone(), c);
            }
            Ok(())
        })?;
        s.prune()?;
        Ok(s)
    }
    pub fn configure(&mut self, prefs: Value, folders: Value, snippets: Value) -> Result<()> {
        let data = json!({"prefs":prefs,"folders":folders,"snippets":snippets});
        self.db.transaction(|db| {
            write(db, "config", data.to_string().as_bytes())?;
            if folders != self.folders {
                for c in self.items.values().filter(|c| !c.folders.is_empty()) {
                    index(db, c, self.fts, &folders)?;
                }
            }
            Ok(())
        })?;
        self.prefs = prefs;
        self.folders = folders;
        self.snippets = snippets;
        Ok(())
    }
    pub fn save(&mut self, c: Clip, png: &[u8]) -> Result<()> {
        let bytes = serde_json::to_vec(&c).map_err(|_| "db")?;
        self.db.transaction(|db| {
            write(db, &format!("c:{}", c.id), &bytes)?;
            if !png.is_empty() {
                write(db, &format!("i:{}", c.id), png)?;
            }
            index(db, &c, self.fts, &self.folders)
        })?;
        self.items.insert(c.id.clone(), c);
        Ok(())
    }
    pub fn record(&mut self, mut c: Clip, png: &[u8]) -> Result<()> {
        c.identify(png);
        c.time = now();
        let id = c.id.clone();
        if let Some(old) = self.items.get(&id) {
            c = Clip {
                app: c.app,
                icon: c.icon,
                time: c.time,
                ..old.clone()
            };
            if !flag(&self.prefs, "dedup", true) {
                c.id = format!("{id}-{}", c.time);
                c.pinned = false;
                c.favorite = false;
                c.tags.clear();
                c.folders.clear();
                c.uses = 0
            }
        }
        let id = c.id.clone();
        self.save(c, png)?;
        if self.collect {
            self.queue.push(id)
        }
        self.prune()
    }
    pub fn image(&mut self, id: &str) -> Result<Vec<u8>> {
        let rows = self
            .db
            .run("SELECT data FROM vault WHERE id=?", &[&format!("i:{id}")])?;
        read(rows.first().ok_or("missing")?)
    }
    pub fn remove(&mut self, ids: &[String], undo: bool) -> Result<()> {
        let mut last = None;
        if undo && ids.len() == 1 {
            if let Some(c) = self.items.get(&ids[0]).cloned() {
                let png = if c.kind == "image" {
                    self.image(&c.id)?
                } else {
                    vec![]
                };
                last = Some((c, png));
            }
        }
        self.db.transaction(|db| {
            for id in ids {
                db.run("DELETE FROM docs WHERE id=?", &[id])?;
                db.run(
                    "DELETE FROM vault WHERE id IN (?,?)",
                    &[&format!("c:{id}"), &format!("i:{id}")],
                )?;
            }
            Ok(())
        })?;
        for id in ids {
            self.items.remove(id);
        }
        self.queue.retain(|id| self.items.contains_key(id));
        self.undo = last;
        Ok(())
    }
    pub fn prune(&mut self) -> Result<()> {
        let days = num(&self.prefs, "days", 30);
        let min = if days == 0 {
            0
        } else {
            now().saturating_sub(days.saturating_mul(86400000))
        };
        let cap = num(&self.prefs, "limit", 10000) as usize;
        let max = num(&self.prefs, "mb", 512).saturating_mul(1048576);
        let mut total = self.items.values().map(|c| c.size as u64).sum::<u64>();
        let mut items = self
            .items
            .values()
            .filter(|c| !c.pinned && !c.favorite)
            .collect::<Vec<_>>();
        if self.items.len() <= cap && total <= max && items.iter().all(|c| c.time >= min) {
            return Ok(());
        }
        items.sort_by_key(|c| c.time);
        let mut ids = vec![];
        for c in items {
            if self.items.len() - ids.len() <= cap && total <= max && c.time >= min {
                break;
            }
            total -= c.size as u64;
            ids.push(c.id.clone());
        }
        if !ids.is_empty() {
            self.remove(&ids, false)?;
        }
        Ok(())
    }
    // Ctrl+V belongs to Windows outside an active, automatic paste session.
    pub fn ctrl_queue(&self) -> bool {
        self.collect
            && !self.private
            && !self.paused
            && !self.queue.is_empty()
            && self.prefs["mode"] != "manualMode"
    }
    pub fn next(&self) -> usize {
        if self.prefs["mode"] == "reverse" {
            self.queue.len().saturating_sub(1)
        } else {
            0
        }
    }
    pub fn finish_queue_paste(&mut self, id: &str, success: bool) {
        if !success {
            return;
        }
        let position = if self.prefs["mode"] == "reverse" {
            self.queue.iter().rposition(|i| i == id)
        } else {
            self.queue.iter().position(|i| i == id)
        };
        if let Some(i) = position {
            self.skip(i)
        }
    }
    pub fn skip(&mut self, i: usize) {
        if i < self.queue.len() {
            self.previous = self.queue.remove(i);
            self.done += 1;
            if self.queue.is_empty() && flag(&self.prefs, "stop", false) {
                self.collect = false
            }
        }
    }
}
