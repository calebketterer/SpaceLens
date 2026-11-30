mod dock;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
static CANCEL: AtomicBool = AtomicBool::new(false);
static BYTES: AtomicU64 = AtomicU64::new(0);
static ALLOCATED: AtomicU64 = AtomicU64::new(0);
static FILES: AtomicU64 = AtomicU64::new(0);
static FOLDERS: AtomicU64 = AtomicU64::new(0);
#[tauri::command]
fn cancel_scan() { CANCEL.store(true, Ordering::Relaxed); }
#[tauri::command]
fn scan_progress() -> serde_json::Value { serde_json::json!({"bytes": BYTES.load(Ordering::Relaxed), "allocated": ALLOCATED.load(Ordering::Relaxed), "allocatedKnown": cfg!(unix), "files": FILES.load(Ordering::Relaxed), "folders": FOLDERS.load(Ordering::Relaxed)}) }
#[tauri::command]
async fn choose_folder() -> Option<String> { rfd::AsyncFileDialog::new().pick_folder().await.map(|p| p.path().to_string_lossy().into_owned()) }
use std::{fs, path::{Path, PathBuf}, time::Instant};

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct FsNode { name: String, path: String, size: u64, is_dir: bool, children: Vec<FsNode> }
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ScanResult { root: FsNode, elapsed_ms: u128, files: u64, folders: u64, inaccessible: u64 }

fn node_name(path: &Path) -> String {
    path.file_name().map(|s| s.to_string_lossy().to_string()).filter(|s| !s.is_empty())
        .unwrap_or_else(|| path.to_string_lossy().to_string())
}

// Symlinks are intentionally not followed, preventing cycles and duplicate traversal.
fn scan_node(path: &Path, files: &mut u64, folders: &mut u64, inaccessible: &mut u64, seen: &mut std::collections::HashSet<(u64,u64)>) -> FsNode {
    let display_path = path.to_string_lossy().to_string();
    let name = node_name(path);
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => { *inaccessible += 1; return FsNode { name, path: display_path, size: 0, is_dir: false, children: vec![] }; }
    };
    #[cfg(target_os = "windows")]
    { use std::os::windows::fs::MetadataExt; if meta.file_attributes() & 0x400 != 0 { *inaccessible += 1; return FsNode { name, path: display_path, size: 0, is_dir: false, children: vec![] }; } }
    if !meta.is_dir() || meta.file_type().is_symlink() {
        BYTES.fetch_add(meta.len(), Ordering::Relaxed);
        #[cfg(unix)] { use std::os::unix::fs::MetadataExt; if meta.nlink() <= 1 || seen.insert((meta.dev(),meta.ino())) { ALLOCATED.fetch_add(meta.blocks().saturating_mul(512), Ordering::Relaxed); } }
        *files += 1; FILES.fetch_add(1, Ordering::Relaxed);
        return FsNode { name, path: display_path, size: meta.len(), is_dir: false, children: vec![] };
    }
    *folders += 1; FOLDERS.fetch_add(1, Ordering::Relaxed);
    let mut children = Vec::new();
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(_) => { *inaccessible += 1; return FsNode { name, path: display_path, size: 0, is_dir: true, children }; }
    };
    let mut total = 0u64;
    for entry in entries {
        if CANCEL.load(Ordering::Relaxed) { break; }
        match entry {
            Ok(entry) => { let ep = entry.path();
                #[cfg(target_os = "linux")]
                if [Path::new("/proc"), Path::new("/sys"), Path::new("/dev"), Path::new("/run")].contains(&ep.as_path()) { *inaccessible += 1; continue; }
                #[cfg(target_os = "macos")]
                if ep == Path::new("/System/Volumes") || ep == Path::new("/Volumes") { *inaccessible += 1; continue; }
                let child = scan_node(&ep, files, folders, inaccessible, seen); total = total.saturating_add(child.size); children.push(child); }
            Err(_) => *inaccessible += 1,
        }
    }
    children.sort_by(|a,b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
    FsNode { name, path: display_path, size: total, is_dir: true, children }
}

#[tauri::command]
fn home_path() -> String {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".")).to_string_lossy().to_string()
}

#[tauri::command]
fn locations() -> Vec<String> {
    let mut out = Vec::new();
    #[cfg(target_os = "windows")]
    for letter in b'A'..=b'Z' { let p = format!("{}:\\", letter as char); if Path::new(&p).exists() { out.push(p); } }
    #[cfg(not(target_os = "windows"))]
    {
        out.push("/".to_string());
        #[cfg(target_os = "macos")]
        if let Ok(entries) = fs::read_dir("/Volumes") { for e in entries.flatten() { if fs::canonicalize(e.path()).ok().as_deref()!=Some(Path::new("/")) { out.push(e.path().to_string_lossy().to_string()); } } }
        #[cfg(target_os = "linux")]
        if let Ok(entries) = fs::read_dir("/mnt") { for e in entries.flatten() { out.push(e.path().to_string_lossy().to_string()); } }
    }
    out
}

fn scan_path_inner(path: String) -> Result<ScanResult, String> {
    let p = PathBuf::from(&path);
    if !p.exists() { return Err(format!("The path does not exist: {path}")); }
    if !p.is_dir() { return Err(format!("Please choose a folder or drive, not a file: {path}")); }
    let started = Instant::now();
    let (mut files, mut folders, mut inaccessible) = (0,0,0);
    let root = scan_node(&p, &mut files, &mut folders, &mut inaccessible, &mut std::collections::HashSet::new());
    if CANCEL.load(Ordering::Relaxed) { return Err("Scan cancelled".into()); }
    Ok(ScanResult { root, elapsed_ms: started.elapsed().as_millis(), files, folders, inaccessible })
}

#[tauri::command]
async fn scan_path(path: String) -> Result<ScanResult, String> {
    CANCEL.store(false, Ordering::Relaxed); BYTES.store(0, Ordering::Relaxed); ALLOCATED.store(0, Ordering::Relaxed); FILES.store(0, Ordering::Relaxed); FOLDERS.store(0, Ordering::Relaxed);
    tauri::async_runtime::spawn_blocking(move || scan_path_inner(path))
        .await.map_err(|e| format!("Scanner task failed: {e}"))?
}

#[tauri::command]
fn reveal_path(path: String) -> Result<(), String> {
    let p = PathBuf::from(&path);
    let target = if p.is_file() { p.parent().unwrap_or(&p) } else { &p };
    #[cfg(target_os = "macos")]
    let result = std::process::Command::new("open").arg(target).status();
    #[cfg(target_os = "windows")]
    let result = std::process::Command::new("explorer").arg(target).status();
    #[cfg(target_os = "linux")]
    let result = std::process::Command::new("xdg-open").arg(target).status();
    result.map(|_| ()).map_err(|e| format!("Could not open file manager: {e}"))
}

#[tauri::command]
fn disk_capacity(path: String) -> Result<serde_json::Value, String> {
    let total = fs2::total_space(&path).map_err(|e| e.to_string())?;
    let free = fs2::available_space(&path).map_err(|e| e.to_string())?;
    Ok(serde_json::json!({"total":total,"free":free}))
}
#[tauri::command]
fn resize_window(window: tauri::WebviewWindow, compact: bool, height: f64) -> Result<(), String> {
    let (w,h,minw,minh) = if compact {(740.0,height,560.0,150.0)} else {(1100.0,720.0,760.0,520.0)};
    window.set_min_size(Some(tauri::LogicalSize::new(minw,minh))).map_err(|e|e.to_string())?;
    window.set_size(tauri::LogicalSize::new(w,h)).map_err(|e|e.to_string())?;
    Ok(())
}
#[derive(Serialize)]
struct TrashResult { path: String, error: Option<String> }
#[tauri::command]
async fn trash_items(paths: Vec<String>) -> Result<Vec<TrashResult>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        paths.into_iter().map(|path| {
            let p = Path::new(&path);
            let result = (|| -> Result<(), String> {
                if !p.is_absolute() || p.parent().is_none() || p.components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::CurDir)) { return Err("Unsafe path".into()); }
                let meta = fs::symlink_metadata(p).map_err(|e| e.to_string())?;
                if meta.file_type().is_symlink() { return Err("Symbolic links are not supported for removal".into()); }
                #[cfg(target_os="windows")]
                { use std::os::windows::fs::MetadataExt; if meta.file_attributes() & 0x400 != 0 { return Err("Reparse points are not supported".into()); } }
                let canonical = fs::canonicalize(p).map_err(|e| e.to_string())?;
                if canonical.parent().is_none() { return Err("Cannot trash a volume root".into()); }
                #[cfg(unix)]
                { use std::os::unix::fs::MetadataExt; if meta.dev() != fs::metadata(p.parent().unwrap()).map_err(|e| e.to_string())?.dev() { return Err("Cannot trash a mount point".into()); } }
                trash::delete(p).map_err(|e| e.to_string())
            })();
            TrashResult { path, error: result.err() }
        }).collect()
    }).await.map_err(|e| e.to_string())
}
pub fn run() {
    tauri::Builder::default().setup(|_app| {
        #[cfg(target_os = "macos")]
        dock::initialize_icon();
        Ok(())
    }).invoke_handler(tauri::generate_handler![home_path, locations, scan_path, reveal_path, choose_folder, cancel_scan, scan_progress, disk_capacity, resize_window, trash_items, dock::scan_indicator])
        .run(tauri::generate_context!()).expect("error while running SpaceLens");
}
