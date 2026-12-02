use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const SNAPSHOT_VER: u32 = 1;
const KEEP_PER_TOOL: usize = 3;

#[derive(Serialize, Deserialize)]
pub struct Snapshot {
    pub ver: u32,
    pub tool: String,
    pub sig: String,
    pub sim: u8,
    pub saved_ms: u64,
    pub records: Vec<crate::scanner::VideoRecord>,
    pub groups: Vec<(Vec<usize>, u8)>,
    pub items: Vec<crate::model::Item>,
}

fn dir() -> PathBuf {
    crate::config::data_root().join("snapshots")
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn path_for(tool: &str, sig: &str) -> PathBuf {
    let h = blake3::hash(sig.as_bytes()).to_hex().to_string();
    dir().join(format!("{tool}-{}.json", &h[..12]))
}

pub fn save(
    tool: &str,
    sig: &str,
    sim: u8,
    records: Vec<crate::scanner::VideoRecord>,
    groups: Vec<(Vec<usize>, u8)>,
    items: Vec<crate::model::Item>,
) {
    let p = path_for(tool, sig);
    let snap = Snapshot {
        ver: SNAPSHOT_VER,
        tool: tool.to_string(),
        sig: sig.to_string(),
        sim,
        saved_ms: now_ms(),
        records,
        groups,
        items,
    };
    let Ok(txt) = serde_json::to_string(&snap) else {
        return;
    };
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let tmp = p.with_extension("tmp");
    if std::fs::write(&tmp, txt).is_ok() && std::fs::rename(&tmp, &p).is_ok() {
        crate::logging::log(&format!(
            "[snapshot] saved tool={tool} groups={} records={}",
            snap.groups.len(),
            snap.records.len()
        ));
        prune(tool);
    }
}

pub fn load(tool: &str, sig: &str) -> Option<Snapshot> {
    let txt = std::fs::read_to_string(path_for(tool, sig)).ok()?;
    let snap: Snapshot = serde_json::from_str(&txt).ok()?;
    if snap.ver != SNAPSHOT_VER || snap.tool != tool || snap.sig != sig {
        return None;
    }
    Some(snap)
}

/// 每个工具只保留最近几份不同扫描范围的快照
fn prune(tool: &str) {
    let d = dir();
    let Ok(rd) = std::fs::read_dir(&d) else {
        return;
    };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|x| x.to_str())
                .map(|n| n.starts_with(&format!("{tool}-")) && n.ends_with(".json"))
                .unwrap_or(false)
        })
        .filter_map(|p| {
            let t = std::fs::metadata(&p).ok()?.modified().ok()?;
            Some((t, p))
        })
        .collect();
    if files.len() <= KEEP_PER_TOOL {
        return;
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, p) in files.into_iter().skip(KEEP_PER_TOOL) {
        let _ = std::fs::remove_file(p);
    }
}
