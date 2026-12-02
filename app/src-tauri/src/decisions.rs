use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

const DECISION_VER: u32 = 1;

#[derive(Serialize, Deserialize, Clone)]
pub struct Decision {
    pub size: u64,
    pub mtime: u64,
    pub keep: bool,
}

#[derive(Serialize, Deserialize)]
struct DecisionFile {
    ver: u32,
    items: HashMap<String, Decision>,
}

fn path() -> PathBuf {
    crate::config::data_root().join("decisions.json")
}

fn store() -> &'static Mutex<HashMap<String, Decision>> {
    static S: OnceLock<Mutex<HashMap<String, Decision>>> = OnceLock::new();
    S.get_or_init(|| {
        let mut map = HashMap::new();
        if let Ok(txt) = std::fs::read_to_string(path()) {
            if let Ok(f) = serde_json::from_str::<DecisionFile>(&txt) {
                if f.ver == DECISION_VER {
                    map = f.items;
                }
            }
        }
        Mutex::new(map)
    })
}

fn save_locked(map: &HashMap<String, Decision>) {
    let p = path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let file = DecisionFile {
        ver: DECISION_VER,
        items: map.clone(),
    };
    if let Ok(txt) = serde_json::to_string(&file) {
        let tmp = p.with_extension("tmp");
        if std::fs::write(&tmp, txt).is_ok() {
            let _ = std::fs::rename(tmp, p);
        }
    }
}

fn key(p: &Path) -> String {
    crate::walk::norm(p)
}

/// 只有文件大小和修改时间都没变时，旧决策才继续生效
pub fn get(p: &Path, size: u64) -> Option<bool> {
    let k = key(p);
    let map = store().lock().ok()?;
    let d = map.get(&k)?;
    if d.size != size || d.mtime != crate::cache::mtime(p) {
        return None;
    }
    Some(d.keep)
}

pub fn set(p: &Path, keep: bool) {
    let Ok(md) = std::fs::metadata(p) else {
        return;
    };
    let k = key(p);
    let Ok(mut map) = store().lock() else {
        return;
    };
    map.insert(
        k,
        Decision {
            size: md.len(),
            mtime: crate::cache::mtime(p),
            keep,
        },
    );
    save_locked(&map);
}

pub fn set_many(paths: &[String], keep: bool) {
    let Ok(mut map) = store().lock() else {
        return;
    };
    let mut changed = false;
    for p in paths {
        let path = Path::new(p);
        let Ok(md) = std::fs::metadata(path) else {
            continue;
        };
        map.insert(
            key(path),
            Decision {
                size: md.len(),
                mtime: crate::cache::mtime(path),
                keep,
            },
        );
        changed = true;
    }
    if changed {
        save_locked(&map);
    }
}

/// 文件被移入隔离区或彻底删除后，清掉对应决策；以后恢复/重新出现时按新文件处理
pub fn clear(paths: &[String]) {
    let Ok(mut map) = store().lock() else {
        return;
    };
    let mut changed = false;
    for p in paths {
        if map.remove(&key(Path::new(p))).is_some() {
            changed = true;
        }
    }
    if changed {
        save_locked(&map);
    }
}
