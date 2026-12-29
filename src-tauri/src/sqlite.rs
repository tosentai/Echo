//! Small owning wrapper for the Windows SQLite runtime. The connection is serialized by Store.
use crate::Result;
use std::{
    ffi::{c_void, CString},
    ptr::null_mut,
};
type Ptr = *mut c_void;
#[link(name = "winsqlite3")]
extern "C" {
    fn sqlite3_open(name: *const i8, db: *mut Ptr) -> i32;
    fn sqlite3_close(db: Ptr) -> i32;
    fn sqlite3_prepare_v2(db: Ptr, sql: *const i8, len: i32, stmt: *mut Ptr, tail: Ptr) -> i32;
    fn sqlite3_bind_text(stmt: Ptr, idx: i32, v: *const u8, len: i32, free: Ptr) -> i32;
    fn sqlite3_step(stmt: Ptr) -> i32;
    fn sqlite3_column_count(stmt: Ptr) -> i32;
    fn sqlite3_column_text(stmt: Ptr, idx: i32) -> *const u8;
    fn sqlite3_column_bytes(stmt: Ptr, idx: i32) -> i32;
    fn sqlite3_finalize(stmt: Ptr) -> i32;
}
pub struct Db(Ptr);
// No pointer escapes a method. Calls require an exclusive borrow.
unsafe impl Send for Db {}
impl Drop for Db {
    fn drop(&mut self) {
        unsafe {
            sqlite3_close(self.0);
        }
    }
}
struct Statement(Ptr);
impl Drop for Statement {
    fn drop(&mut self) {
        unsafe {
            sqlite3_finalize(self.0);
        }
    }
}
impl Db {
    pub fn open(path: &str) -> Result<Self> {
        let name = CString::new(path).map_err(|_| "db")?;
        unsafe {
            let mut db = Self(null_mut());
            if sqlite3_open(name.as_ptr(), &mut db.0) != 0 {
                return Err("db".into());
            }
            Ok(db)
        }
    }
    pub fn run(&mut self, sql: &str, args: &[&str]) -> Result<Vec<Vec<String>>> {
        unsafe {
            let mut s = Statement(null_mut());
            if sqlite3_prepare_v2(
                self.0,
                sql.as_ptr().cast(),
                sql.len() as i32,
                &mut s.0,
                null_mut(),
            ) != 0
                || s.0.is_null()
            {
                return Err("sql".into());
            }
            // SQLITE_STATIC is safe here because arguments outlive the statement.
            for (i, a) in args.iter().enumerate() {
                if sqlite3_bind_text(
                    s.0,
                    i as i32 + 1,
                    a.as_ptr(),
                    a.len().try_into().map_err(|_| "size")?,
                    null_mut(),
                ) != 0
                {
                    return Err("bind".into());
                }
            }
            let mut rows = Vec::new();
            loop {
                match sqlite3_step(s.0) {
                    101 => return Ok(rows),
                    100 => {
                        let mut row = Vec::new();
                        for i in 0..sqlite3_column_count(s.0) {
                            let p = sqlite3_column_text(s.0, i);
                            let n = sqlite3_column_bytes(s.0, i);
                            row.push(if p.is_null() {
                                String::new()
                            } else {
                                String::from_utf8_lossy(std::slice::from_raw_parts(p, n as usize))
                                    .into_owned()
                            })
                        }
                        rows.push(row)
                    }
                    _ => return Err("disk".into()),
                }
            }
        }
    }
    pub fn transaction<T>(&mut self, f: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        self.run("BEGIN IMMEDIATE", &[])?;
        let r = f(self).and_then(|v| {
            self.run("COMMIT", &[])?;
            Ok(v)
        });
        if r.is_err() {
            let _ = self.run("ROLLBACK", &[]);
        }
        r
    }
}
