//! Backup with a password, restore onto an empty phone, and a readable export.
use crate::{crypt::*, db::{e, App, R}};
use od_core::time;
use rusqlite::Connection;
use serde_json::{json, Value};
use std::{io::{Read, Write}, path::{Path, PathBuf}};

const MAGIC: &[u8] = b"OURDAYS2";
const CHUNK: usize = 1 << 20;
/// Sealed in pieces, so a big photo folder never has to fit in memory. Each piece knows its number and whether it is the last.
fn seal_file(key: &[u8; 32], salt: &[u8], from: &Path, to: &Path) -> R<u64> {
    let (mut i, mut o) = (std::fs::File::open(from).map_err(e)?, std::io::BufWriter::new(std::fs::File::create(to).map_err(e)?));
    o.write_all(MAGIC).map_err(e)?; o.write_all(salt).map_err(e)?; let mut left = i.metadata().map_err(e)?.len(); let mut n = 0u32;
    loop {
        let mut b = vec![0u8; left.min(CHUNK as u64) as usize]; i.read_exact(&mut b).map_err(e)?; left -= b.len() as u64;
        let c = seal(key, format!("{n}:{}", left == 0).as_bytes(), &b)?; o.write_all(&(c.len() as u32).to_le_bytes()).map_err(e)?; o.write_all(&c).map_err(e)?; n += 1;
        if left == 0 { break }
    }
    let f = o.into_inner().map_err(e)?; f.sync_all().map_err(e)?; Ok(f.metadata().map_err(e)?.len())
}
fn open_file(pw: &str, from: &Path, to: &Path) -> R<()> {
    let mut i = std::io::BufReader::new(std::fs::File::open(from).map_err(e)?); let mut h = [0u8; 24];
    if i.read_exact(&mut h).is_err() || &h[..8] != MAGIC { return Err("That is not an Our Days backup".into()) }
    let key = from_password(pw, &h[8..])?; let mut o = std::fs::File::create(to).map_err(e)?; let mut n = 0u32; let mut l = [0u8; 4]; i.read_exact(&mut l).map_err(|_| "The backup is damaged")?;
    loop {
        let len = u32::from_le_bytes(l) as usize; if len > CHUNK + 64 { return Err("The backup is damaged".into()) }
        let mut b = vec![0u8; len]; i.read_exact(&mut b).map_err(|_| "The backup is damaged")?;
        let last = i.read_exact(&mut l).is_err(); o.write_all(&open(&key, format!("{n}:{last}").as_bytes(), &b)?).map_err(e)?; n += 1;
        if last { break }
    }
    o.sync_all().map_err(e)
}
impl App {
    fn out(&self, name: &str) -> R<PathBuf> { let d = self.dir.join("export"); std::fs::create_dir_all(&d).map_err(e)?; Ok(d.join(name)) }
    pub fn backup(&mut self, pw: &str) -> R<PathBuf> {
        if pw.chars().count() < 8 { return Err("Use at least 8 characters".into()) }
        let tmp = self.out("snapshot.tmp")?; let _ = std::fs::remove_file(&tmp);
        self.db.execute("VACUUM INTO ?", [tmp.to_string_lossy()]).map_err(e)?;
        let plain = self.out("backup.tmp")?; let mut z = zip::ZipWriter::new(std::fs::File::create(&plain).map_err(e)?); let o = zip::write::SimpleFileOptions::default().large_file(true);
        z.start_file("days.db", o).map_err(e)?; std::io::copy(&mut std::fs::File::open(&tmp).map_err(e)?, &mut z).map_err(e)?; let _ = std::fs::remove_file(&tmp);
        // the pairing key is inside, so a restored phone is still paired. The AI key is not.
        z.start_file("secrets.json", o).map_err(e)?; z.write_all(json!({"sync_key": self.secrets.get("sync_key")}).to_string().as_bytes()).map_err(e)?;
        for f in std::fs::read_dir(self.dir.join("photos")).map_err(e)?.flatten() { z.start_file(format!("photos/{}", f.file_name().to_string_lossy()), o).map_err(e)?; std::io::copy(&mut std::fs::File::open(f.path()).map_err(e)?, &mut z).map_err(e)?; }
        z.finish().map_err(e)?; let salt = random::<16>()?;
        let p = self.out(&format!("ourdays-backup-{}.odb", time::date_str(self.today())))?; let r = seal_file(&from_password(pw, &salt)?, &salt, &plain, &p); let _ = std::fs::remove_file(&plain); let bytes = r?;
        self.log("info", "backup", json!({"bytes": bytes}), None); Ok(p)
    }
    /// Checks everything before it touches the data on the phone.
    pub fn restore(&mut self, file: &Path, pw: &str) -> R<Value> {
        let plain = self.out("restore.zip")?; let r = open_file(pw, file, &plain).and_then(|_| self.restore_from(&plain)); let _ = std::fs::remove_file(&plain); r
    }
    fn restore_from(&mut self, plain: &Path) -> R<Value> {
        let mut z = zip::ZipArchive::new(std::io::BufReader::new(std::fs::File::open(plain).map_err(e)?)).map_err(e)?;
        let get = |z: &mut zip::ZipArchive<std::io::BufReader<std::fs::File>>, n: &str| -> R<Vec<u8>> { let mut v = vec![]; z.by_name(n).map_err(e)?.read_to_end(&mut v).map_err(e)?; Ok(v) };
        let tmp = self.out("restore.tmp")?; std::fs::write(&tmp, get(&mut z, "days.db")?).map_err(e)?;
        let src = Connection::open(&tmp).map_err(e)?;
        let ok: String = src.query_row("PRAGMA integrity_check", [], |r| r.get(0)).map_err(e)?; let v: i64 = src.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(e)?;
        let mine: i64 = self.db.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(e)?;
        if ok != "ok" { return Err("The backup is damaged".into()) } if v > mine { return Err("This backup was made by a newer version. Update the app first.".into()) }
        let names: Vec<String> = z.file_names().map(String::from).collect();
        for n in names.iter().filter(|n| n.starts_with("photos/")) { let base = Path::new(n).file_name().unwrap_or_default().to_owned(); let d = get(&mut z, n)?; std::fs::write(self.dir.join("photos").join(base), d).map_err(e)?; }
        { let bk = rusqlite::backup::Backup::new(&src, &mut self.db).map_err(e)?; bk.run_to_completion(200, std::time::Duration::ZERO, None).map_err(e)?; }
        drop(src); let _ = std::fs::remove_file(&tmp);
        let s: Value = serde_json::from_slice(&get(&mut z, "secrets.json")?).unwrap_or(Value::Null);
        self.secret("sync_key", s["sync_key"].as_str().map(String::from)); self.touch_all()?;
        let _ = self.db.query_row("PRAGMA journal_mode=WAL", [], |r| r.get::<_, String>(0));
        self.log("info", "restore", json!({}), None); Ok(json!({"ok": true, "theme": self.me()}))
    }
    /// Everything in plain files: open this only where nobody else can see it.
    pub fn export_all(&mut self) -> R<PathBuf> {
        let p = self.out(&format!("ourdays-export-{}.zip", time::date_str(self.today())))?;
        let mut z = zip::ZipWriter::new(std::fs::File::create(&p).map_err(e)?); let o = zip::write::SimpleFileOptions::default();
        let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\"")); let money = |c: i64| format!("{}.{:02}", c / 100, c % 100);
        let mut csv = String::from("date,arrive,leave,place,type,who,minutes,drive_minutes,km,spent_red,spent_pink,photos\r\n"); let mut days = vec![]; let h = self.history();
        for s in &h {
            let (d, _) = self.compute(s.n, &h, &mut vec![]); let t = self.text_for(&d);
            for r in &d.rows { csv += &format!("{},{},{},{},{},{},{},{},{:.1},{},{},{}\r\n", d.date, time::hm(r.t, r.tz), time::hm(r.end, r.tz), q(&r.name), r.ptype, r.who, r.minutes, r.leg.as_ref().map_or(0, |l| l.minutes), r.leg.as_ref().map_or(0.0, |l| l.m / 1000.0), money(r.spend[0]), money(r.spend[1]), r.photos.len()); }
            let notes: Vec<Value> = ["red", "pink"].iter().filter_map(|w| self.one::<Value>("note", &format!("{}:{w}", d.date))).collect(); days.push(json!({"day": d, "text": t, "notes": notes}));
        }
        z.start_file("days.json", o).map_err(e)?; z.write_all(serde_json::to_string_pretty(&json!({"days": days, "places": self.all::<Value>("place"), "special_dates": self.all::<Value>("special")})).map_err(e)?.as_bytes()).map_err(e)?;
        z.start_file("stops.csv", o).map_err(e)?; z.write_all(csv.as_bytes()).map_err(e)?;
        for f in std::fs::read_dir(self.dir.join("photos")).map_err(e)?.flatten() { z.start_file(format!("photos/{}", f.file_name().to_string_lossy()), o).map_err(e)?; std::io::copy(&mut std::fs::File::open(f.path()).map_err(e)?, &mut z).map_err(e)?; }
        z.finish().map_err(e)?; Ok(p)
    }
}
