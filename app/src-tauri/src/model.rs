use serde::{Deserialize, Serialize};

#[derive(Serialize, Clone, Debug)]
pub struct GroupSummary {
    pub id: u64,
    pub sim: u8,
    pub file_count: usize,
    pub total_bytes: u64,
    pub covers: Vec<String>,
    pub names: Vec<String>,
    /// 组内每个文件都已明确保留
    pub kept: bool,
    /// 还没有决策的新文件数量
    pub fresh: usize,
    /// 已明确标记删除、但还没执行的文件数量
    pub delete_count: usize,
}

#[derive(Serialize, Clone, Debug)]
pub struct FrameRef {
    pub url: String,
    pub at: f32,
}

#[derive(Serialize, Clone, Debug)]
pub struct FileEntry {
    pub path: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub bitrate: u32,
    pub duration: f32,
    pub size: u64,
    pub keep: bool,
    /// 新出现、还没有明确决策的文件
    pub pending: bool,
    pub frames: Vec<FrameRef>,
}

#[derive(Serialize, Clone, Debug)]
pub struct Evidence {
    pub matched_frames: usize,
    pub total_frames: usize,
    pub longest_run: usize,
    pub avg_hamming: f32,
}

#[derive(Serialize, Clone, Debug)]
pub struct GroupDetail {
    pub group: GroupSummary,
    pub files: Vec<FileEntry>,
    pub evidence: Evidence,
}

#[derive(Serialize, Clone, Debug)]
pub struct ScanProgress {
    pub done: usize,
    pub total: usize,
    pub current: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct ScanSummary {
    pub groups: usize,
    pub files: usize,
    pub matched_files: usize,
    pub failed: usize,
    pub elapsed_ms: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Item {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub detail: String,
    pub kind: String,
}
