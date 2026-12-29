use crate::{sqlite::Db, Result};
use serde::Deserialize;
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Search {
    pub q: String,
    pub kind: String,
    pub folder: String,
    pub favorite: bool,
    pub sort: String,
    pub today: u64,
    pub yesterday: u64,
    pub offset: usize,
}
impl Search {
    pub fn find(&self, db: &mut Db, fts: bool) -> Result<Vec<String>> {
        let mut cond = vec!["1".to_string()];
        let mut args = Vec::<String>::new();
        let mut terms = vec![];
        if !self.kind.is_empty() {
            cond.push("kind=?".into());
            args.push(self.kind.clone())
        }
        if self.favorite {
            cond.push("fav=1".into())
        }
        if !self.folder.is_empty() {
            cond.push("instr(folders,?)>0".into());
            args.push(format!("|{}|", self.folder))
        }
        let q = self.q.to_lowercase();
        for term in q.split_whitespace() {
            match term.split_once(':') {
                Some(("is", "favorite")) => cond.push("fav=1".into()),
                Some(("is", "pinned")) => cond.push("pin=1".into()),
                Some(("date", "today")) => {
                    cond.push("ts>=?".into());
                    args.push(self.today.to_string())
                }
                Some(("date", "yesterday")) => {
                    cond.push("ts>=? AND ts<?".into());
                    args.extend([self.yesterday.to_string(), self.today.to_string()])
                }
                Some((k @ ("tag" | "folder" | "app" | "type" | "date"), v)) => {
                    let col = match k {
                        "tag" => "tags",
                        "folder" => "names",
                        "app" => "app",
                        "date" => "day",
                        _ => "kind",
                    };
                    cond.push(format!("instr({col},?)>0"));
                    args.push(if v == "vscode" && k == "app" {
                        "code".into()
                    } else {
                        v.into()
                    })
                }
                _ if fts && term.chars().count() >= 3 => {
                    terms.push(format!("\"{}\"", term.replace('"', "\"\"")))
                }
                _ => {
                    cond.push("instr(body,?)>0".into());
                    args.push(term.into())
                }
            }
        }
        let mut join = "";
        let mut rank = "";
        if !terms.is_empty() {
            join = "JOIN ft ON ft.rowid=d.rowid";
            cond.push("ft MATCH ?".into());
            args.push(terms.join(" AND "));
            rank = "rank,"
        }
        let order = match self.sort.as_str() {
            "uses" => "uses DESC,ts DESC",
            "old" => "ts ASC",
            _ => "ts DESC",
        };
        let sql=format!("SELECT id FROM docs d {join} WHERE {} ORDER BY pin DESC,{rank}{order},d.rowid DESC LIMIT 100 OFFSET {}",cond.join(" AND "),self.offset);
        let refs = args.iter().map(|s| s.as_str()).collect::<Vec<_>>();
        Ok(db
            .run(&sql, &refs)?
            .into_iter()
            .map(|mut r| r.remove(0))
            .collect())
    }
}
