use crate::value::*;
//use crate::value::{ENV_STORE_FOLDER, MAX_SPARE, PRESETS_DIR, PRESETS_FILE, PRESETS_LOCK};
//use crate::
use serde::{Deserialize, Serialize};
//use serde_json::{Result, Value};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
//use std::process::*;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Preset {
    pub name: String,
    pub case: char,
    pub spec: String,
    #[serde(default)]
    pub wrote: u64,
}

pub struct Store {
    pub dir: PathBuf,
}

impl Store {
    pub fn default_file_path() -> Self {
        if let Ok(d) = std::env::var(ENV_STORE_FOLDER) {
            if !d.trim().is_empty() { return Self::at(PathBuf::from(d.trim())); }
        }
        for key in ["USERPROFILE", "HOME"] {
            if let Ok(h) = std::env::var(key) {
                if !h.is_empty() { return Self::at(PathBuf::from(h).join(PRESETS_DIR)); }
            }
        }
        Self::at(PathBuf::from(".").join(PRESETS_DIR))
    }
    pub fn at(dir: PathBuf) -> Self { Self { dir } }
    pub fn file(&self) -> PathBuf { self.dir.join(PRESETS_DIR) }
    fn lock(&self, exclusive: bool) -> io::Result<File> {
        fs::create_dir_all(&self.dir)?;
        let f = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.dir.join(PRESETS_LOCK))?;
        if exclusive { f.lock()?; } else { f.lock_shared()?; }
        Ok(f)
    }
    pub fn load(&self) -> Vec<Preset> {
        let _guard = self.lock(false).ok();
        match fs::read_to_string(self.file()) {
            Ok(t) => parse_jsonl(&t),
            Err(_) => Vec::new(),
        }
    }
    pub fn append(&self,
        name: &str,
        case: char,
        spec: &str,
        spare_dir: Option<&Path>) -> Result<Option<PathBuf>, String> {
        if name.is_empty() || name.contains(char::is_whitespace) {
            return Err(" ''_'' ".into());
        }
        let rec = Preset { name: name.into(), case, spec: spec.into(), wrote: now_secs() };
        let mut jline = serde_json::to_string(&rec).map_err(|e| format!("err -> {e}"))?;
        jline.push('\n');
        let _guard = self.lock(true).map_err(|e| format!(" lock -> {e}"))?;
        let path = self.file();
        let mut h = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| format!(" open {} -> {e}", path.display()))?;
        h.write_all(jline.as_bytes())
            .map_err(|e| format!(" write {} -> {e}", path.display()))?;
        h.flush().map_err(|e| format!(" flush {} -> {e}", path.display()))?;
        drop(h);

        match spare_dir {
            Some(d) => spare(&path, d).map(Some),
            None => Ok(None),
        }
    }
    pub fn copy_to(&self, dest_dir: &Path) -> Result<PathBuf, String> {
        let dest = dest_dir.join(PRESETS_FILE);
        if dest == self.file() { return Ok(dest); } // do not copy master onto itself!
        let bytes = {
            let _guard = self.lock(false).ok();
            fs::read(self.file()).map_err(|e| format!(" read master -> {e}"))?
        };
        let tmp = dest_dir.join(format!("{PRESETS_FILE}.{}.tmp", std::process::id()));
        fs::write(&tmp, &bytes).map_err(|e| format!(" write {} -> {e}", tmp.display()))?;
        fs::rename(&tmp, &dest).map_err(|e| format!(" rename {} -> {e}", dest.display()))?;
        Ok(dest)
    }
        //pub fn move_stale
}

pub fn parse_jsonl(text: &str) -> Vec<Preset> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<Preset>(l).ok())
        .collect()
}

pub fn find(list: &[Preset], name: &str) -> Option<usize> {
    list.iter().rposition(|p| p.name == name)
}

fn spare(src: &Path, dir: &Path) -> Result<PathBuf, String> {
    let bytes = fs::read(src).map_err(|e| format!(" read {} -> {e}", src.display()))?;
    for n in 1..=MAX_SPARE {
        let p = dir.join(format!("{BACKUP_NAME}.{n:03}.jsonl"));
        match OpenOptions::new().write(true).create_new(true).open(&p) {
            Ok(mut f) => {
                f.write_all(&bytes).map_err(|e| format!(" write {} -> {e}", p.display()))?;
                return Ok(p);
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!(" create {} -> {e}", p.display())),
        }
    }
    Err(" spare cap reached --  delete some non-automatically!".into())
}

pub fn working_dir() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn exe_dir() -> PathBuf {
    std::env::current_exe().ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[cfg(test)]
pub fn temp_store(tmp: &str) -> Store {
    let dir = std::env::temp_dir().join(format!("qx{}{tmp}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    Store::at(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jsonl_keeps_spaces_complete() {
        let s = temp_store("spaces");
        s.append("asdf", '&', "NORTH EAST SOUTH WEST", None).unwrap();
        let ps = s.load();
        assert_eq!(ps[0].spec, "NORTH EAST SOUTH WEST");
        assert_eq!(ps[0].case, '&');
    }
    #[test]
    fn line_breaks_skip_non_fatally() {
        let ps = parse_jsonl(
            "{\"name\":\"a\",\"case\":\"!\",\"spec\":\"key\"}\n\nnot jsonl\n{\"name\":\"b\",\"ca}");
        assert_eq!(ps.len(), 1);
        assert_eq!(ps[0].wrote, 0);
    }
    #[test]
    fn newest_duplicate_wins() {
        let s = temp_store("dupes");
        s.append("k", '!', "OLD", None).unwrap();
        s.append("k", '!', "NEW", None).unwrap();
        let ps = s.load();
        assert_eq!(ps[find(&ps, "k").unwrap()].spec, "NEW");
        assert_eq!(ps.len(), 2);
    }
    #[test]
    fn concurrent_appends_always_complete() {
        let s = temp_store("conc");
        let handles: Vec<_> = (0..8).map(|t| {
            let dir = s.dir.clone();
            std::thread::spawn(move || {
                let store = Store::at(dir);
                for i in 0..25 {
                    store.append(&format!("t{t}_{i}"), '&', "NORTH EAST SOUTH WEST", None).unwrap();
                }
            })
        }).collect();
        for h in handles { h.join().unwrap(); }
        let all = s.load();
        assert_eq!(all.len(), 200);
        assert!(all.iter().all(|p| p.spec == "NORTH EAST SOUTH WEST"));
    }
    #[test]
    fn no_duplicate_copied_filenames() {
        let s = temp_store("copies");
        s.append("a", '&', "X", None).unwrap();
        let src = s.file();
        let dir = s.dir.join("copies");
        fs::create_dir_all(&dir).unwrap();
        let handles: Vec<_> = (0..4).map(|_| {
            let (src, dir) = (src.clone(), dir.clone());
            std::thread::spawn(move || {
                (0..10).map(|_| spare(&src, &dir).unwrap()).collect::<Vec<_>>()
            })
        }).collect();
        let mut names: Vec<PathBuf> = handles.into_iter().flat_map(|h| h.join().unwrap()).collect();
        let total = names.len();
        names.sort();
        names.dedup();
        assert_eq!((total, names.len()), (40, 40));
    }
    /*#[test]
    fn single_legacy_tab_file_migration() {
        let s = temp_store("migrate");
        fs::create_dir_all(&s.dir).unwrap();
        fs::write(s.dir.join())
    }*/
}
