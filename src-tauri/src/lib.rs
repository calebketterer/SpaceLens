mod dock;
mod extras;
use serde::{Serialize, Deserialize};
use std::sync::{Mutex, OnceLock};
use tauri::Manager;
static PHASE: Mutex<&str> = Mutex::new("idle");
fn phase(value: &'static str) { if let Ok(mut p)=PHASE.lock(){*p=value;} }
static CURRENT: Mutex<String> = Mutex::new(String::new());
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
static CANCEL: AtomicBool = AtomicBool::new(false);
static BYTES: AtomicU64 = AtomicU64::new(0);
static ALLOCATED: AtomicU64 = AtomicU64::new(0);
static FILES: AtomicU64 = AtomicU64::new(0);
static FOLDERS: AtomicU64 = AtomicU64::new(0);
#[tauri::command]
fn cancel_scan() { CANCEL.store(true, Ordering::Relaxed); }
#[tauri::command]
fn scan_progress() -> serde_json::Value { serde_json::json!({"phase": PHASE.lock().map(|p| *p).unwrap_or("unknown"), "bytes": BYTES.load(Ordering::Relaxed), "allocated": ALLOCATED.load(Ordering::Relaxed), "allocatedKnown": cfg!(unix), "current": CURRENT.lock().map(|v| v.clone()).unwrap_or_default(), "files": FILES.load(Ordering::Relaxed), "folders": FOLDERS.load(Ordering::Relaxed)}) }
#[tauri::command]
async fn choose_folder() -> Option<String> { rfd::AsyncFileDialog::new().pick_folder().await.map(|p| p.path().to_string_lossy().into_owned()) }
use std::{fs, path::{Path, PathBuf}, time::Instant};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct FsNode { name: String, path: String, size: u64, is_dir: bool, children: Vec<FsNode>, #[serde(default)] protected: bool, #[serde(default)] incomplete: bool }
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScanResult { #[serde(default)] timings: std::collections::BTreeMap<String,u128>, root: FsNode, elapsed_ms: u128, files: u64, folders: u64, inaccessible: u64 }

fn node_name(path: &Path) -> String {
    path.file_name().map(|s| s.to_string_lossy().to_string()).filter(|s| !s.is_empty())
        .unwrap_or_else(|| path.to_string_lossy().to_string())
}

// Symlinks are intentionally not followed, preventing cycles and duplicate traversal.
fn scan_node(path: &Path, files: &mut u64, folders: &mut u64, inaccessible: &mut u64, seen: &mut std::collections::HashSet<(u64,u64)>, supplied: Option<fs::Metadata>, deep: bool, root: bool) -> FsNode {
    let display_path = path.to_string_lossy().to_string();
    let name = if !deep && !root && system_folder(path) { if cfg!(windows) { "Windows OS".to_string() } else if cfg!(target_os="macos") && path == Path::new("/System") { "macOS System".to_string() } else { node_name(path) } } else { node_name(path) };
    #[cfg(windows)]
    if !deep && !root && name.eq_ignore_ascii_case("GameSave") && path.parent().and_then(|p|p.file_name()).map(|n|n.to_string_lossy().eq_ignore_ascii_case("XboxGames")).unwrap_or(false) { *inaccessible += 1; return FsNode { name: format!("{} (not scanned)", name), path: display_path, size: 0, is_dir: true, children: vec![], protected: true, incomplete: true }; }
    let meta = match supplied.map(Ok).unwrap_or_else(|| fs::symlink_metadata(path)) {
        Ok(m) => m,
        Err(_) => { *inaccessible += 1; return FsNode { name, path: display_path, size: 0, is_dir: false, children: vec![], protected: path.ancestors().any(system_folder), incomplete: true }; }
    };
    #[cfg(target_os = "windows")]
    { use std::os::windows::fs::MetadataExt; if meta.file_attributes() & 0x400 != 0 { *inaccessible += 1; return FsNode { name, path: display_path, size: 0, is_dir: false, children: vec![], protected: path.ancestors().any(system_folder), incomplete: true }; } }
    if !meta.is_dir() || meta.file_type().is_symlink() {
        BYTES.fetch_add(meta.len(), Ordering::Relaxed);
        #[cfg(unix)] { use std::os::unix::fs::MetadataExt; if meta.nlink() <= 1 || seen.insert((meta.dev(),meta.ino())) { ALLOCATED.fetch_add(meta.blocks().saturating_mul(512), Ordering::Relaxed); } }
        *files += 1; FILES.fetch_add(1, Ordering::Relaxed);
        return FsNode { name, path: display_path, size: meta.len(), is_dir: false, children: vec![], protected: path.ancestors().any(system_folder), incomplete: false };
    }
    *folders += 1; FOLDERS.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut current) = CURRENT.lock() { *current = display_path.clone(); }
    let mut children = Vec::new();
    #[cfg(windows)]
    if !deep && !root && name.eq_ignore_ascii_case("$Recycle.Bin") && path.parent().map(|p|p.parent().is_none()).unwrap_or(false) {
        if let Some(size) = recycle_size(path.parent().unwrap()) {
            BYTES.fetch_add(size, Ordering::Relaxed);
            return FsNode { name, path: display_path, size, is_dir: true, children, protected: true, incomplete: true };
        }
    }
    // Windows system metadata traversal is deliberately opt-in, not merely collapsed.
    #[cfg(windows)]
    if !deep && !root && system_folder(path) {
        return FsNode { name: "Windows OS (not scanned)".into(), path: display_path, size: 0, is_dir: true, children, protected: true, incomplete: true };
    }
    if !deep && !root && (application_folder(path) || system_folder(path)) {
        let before = *inaccessible;
        let size = sum_folder(path, files, folders, inaccessible, seen);
        return FsNode { name, path: display_path, size, is_dir: true, children, protected: path.ancestors().any(system_folder), incomplete: *inaccessible != before };
    }
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(_) => { *inaccessible += 1; return FsNode { name, path: display_path, size: 0, is_dir: true, children, protected: path.ancestors().any(system_folder), incomplete: true }; }
    };
    let mut total = 0u64;
    let mut incomplete = false;
    for entry in entries {
        if CANCEL.load(Ordering::Relaxed) { break; }
        match entry {
            Ok(entry) => { let ep = entry.path();
                #[cfg(target_os = "linux")]
                if [Path::new("/proc"), Path::new("/sys"), Path::new("/dev"), Path::new("/run")].contains(&ep.as_path()) { *inaccessible += 1; continue; }
                #[cfg(target_os = "macos")]
                if ep == Path::new("/System/Volumes") || ep == Path::new("/Volumes") { *inaccessible += 1; continue; }
                let child = scan_node(&ep, files, folders, inaccessible, seen, { #[cfg(windows)] { if !deep && ep.file_name().map(|n|n.to_string_lossy().eq_ignore_ascii_case("GameSave")).unwrap_or(false) && ep.parent().and_then(|p|p.file_name()).map(|n|n.to_string_lossy().eq_ignore_ascii_case("XboxGames")).unwrap_or(false) { None } else { entry.metadata().ok() } } #[cfg(not(windows))] { None } }, deep, false); total = total.saturating_add(child.size); children.push(child); }
            Err(_) => { *inaccessible += 1; incomplete = true; },
        }
    }
    children.sort_by(|a,b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
    FsNode { name, path: display_path, size: total, is_dir: true, children, protected: path.ancestors().any(system_folder), incomplete }
}

// Collapse known application containers without allocating or sorting their descendants.
#[cfg(windows)]
fn recycle_size(root: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[repr(C)] struct Info { cb_size: u32, size: i64, items: i64 }
    #[link(name="shell32")]
    extern "system" { fn SHQueryRecycleBinW(root: *const u16, info: *mut Info) -> i32; }
    let wide: Vec<u16> = root.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut info = Info { cb_size: std::mem::size_of::<Info>() as u32, size: 0, items: 0 };
    if unsafe { SHQueryRecycleBinW(wide.as_ptr(), &mut info) } >= 0 { Some(info.size.max(0) as u64) } else { None }
}
fn system_folder(path: &Path) -> bool {
    #[cfg(windows)] { static SYSTEM: OnceLock<Option<String>> = OnceLock::new(); return SYSTEM.get_or_init(|| std::env::var("SystemRoot").ok()).as_ref().map(|p| path.to_string_lossy().eq_ignore_ascii_case(p)).unwrap_or(false); }
    #[cfg(target_os="macos")] { return path == Path::new("/System") || path == Path::new("/usr") || path == Path::new("/bin") || path == Path::new("/sbin"); }
    #[cfg(not(any(windows,target_os="macos")))] { path == Path::new("/usr") || path == Path::new("/boot") }
}
fn application_folder(path: &Path) -> bool {
    let parent = path.parent().map(|p| p.to_string_lossy().replace('\\', "/").to_lowercase()).unwrap_or_default();
    let name = node_name(path).to_lowercase();
    name.ends_with(".app") || parent.ends_with("/steamapps/common") || parent.ends_with("/epic games") || parent.ends_with("/gog games") || parent.ends_with("/ubisoft game launcher/games") || parent.ends_with("/xboxgames") || ((parent.ends_with("/program files") || parent.ends_with("/program files (x86)")) && !["steam", "ubisoft", "epic games", "gog galaxy", "common files", "windowsapps"].contains(&name.as_str())) || parent.ends_with("/applications")
}
fn sum_folder(path: &Path, files: &mut u64, folders: &mut u64, inaccessible: &mut u64, seen: &mut std::collections::HashSet<(u64,u64)>) -> u64 {
    let mut total = 0u64;
    #[cfg(target_os="macos")]
    if path == Path::new("/System/Volumes") || path == Path::new("/Volumes") { return 0; }
    let entries = match fs::read_dir(path) { Ok(e) => e, Err(_) => { *inaccessible += 1; return 0; } };
    for entry in entries {
        if CANCEL.load(Ordering::Relaxed) { break; }
        let entry = match entry { Ok(e) => e, Err(_) => { *inaccessible += 1; continue; } };
        let m = match entry.metadata() { Ok(m) => m, Err(_) => { *inaccessible += 1; continue; } };
        #[cfg(windows)] { use std::os::windows::fs::MetadataExt; if m.file_attributes() & 0x400 != 0 { *inaccessible += 1; continue; } }
        if m.is_dir() && !m.file_type().is_symlink() {
            if let Ok(mut current) = CURRENT.lock() { *current = entry.path().to_string_lossy().into_owned(); }
            *folders += 1; FOLDERS.fetch_add(1, Ordering::Relaxed);
            total = total.saturating_add(sum_folder(&entry.path(), files, folders, inaccessible, seen));
        } else {
            *files += 1; FILES.fetch_add(1, Ordering::Relaxed); BYTES.fetch_add(m.len(), Ordering::Relaxed);
            #[cfg(unix)] { use std::os::unix::fs::MetadataExt; if m.nlink() <= 1 || seen.insert((m.dev(),m.ino())) { ALLOCATED.fetch_add(m.blocks().saturating_mul(512), Ordering::Relaxed); } }
            total = total.saturating_add(m.len());
        }
    }
    total
}

#[tauri::command]
async fn review_permissions() -> Result<Vec<(String,String)>,String> {
 tauri::async_runtime::spawn_blocking(|| { let home=PathBuf::from(home_path()); let mut results=Vec::new(); for name in ["Desktop","Documents","Downloads","Pictures","Music","Movies",".Trash"] { if name==".Trash" && !cfg!(target_os="macos"){continue;} let path=home.join(name); let status=match fs::read_dir(&path) { Ok(mut entries)=>match entries.next(){Some(Err(e))=>e.to_string(),_=>"Accessible".into()}, Err(e)=>e.to_string() }; let status=if name==".Trash" && status=="Accessible" { let mut total=0u64; let mut pending=vec![path]; let mut complete=true; while let Some(p)=pending.pop(){match fs::symlink_metadata(&p){Ok(m) if m.is_dir() && !m.file_type().is_symlink()=>match fs::read_dir(&p){Ok(entries)=>for entry in entries{match entry{Ok(e)=>pending.push(e.path()),Err(_)=>complete=false}},Err(_)=>complete=false},Ok(m)=>total=total.saturating_add(m.len()),Err(_)=>complete=false}} format!("{} {:.2} GB (logical)",if complete {"Accessible ·"}else{"Partial · at least"},total as f64/1e9) }else{status}; results.push((if name==".Trash" {"Trash (home)".into()}else{name.into()},status)); } results }).await.map_err(|e|e.to_string())
}
#[tauri::command]
fn full_disk_access() -> Result<(),String> {
 #[cfg(target_os="macos")] { std::process::Command::new("open").arg("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles").spawn().map_err(|e|e.to_string())?; Ok(()) }
 #[cfg(not(target_os="macos"))] { Err("Full Disk Access is a macOS setting.".into()) }
}
#[tauri::command]
fn privacy_settings() -> Result<(),String> {
 #[cfg(target_os="macos")] { std::process::Command::new("open").arg("x-apple.systempreferences:com.apple.preference.security?Privacy_FilesAndFolders").spawn().map_err(|e|e.to_string())?; Ok(()) }
 #[cfg(target_os="windows")] { std::process::Command::new("explorer.exe").arg("ms-settings:privacy-filesystem").spawn().map_err(|e|e.to_string())?; Ok(()) }
 #[cfg(all(not(target_os="macos"),not(target_os="windows")))] { std::process::Command::new("xdg-open").arg(home_path()).spawn().map_err(|e|e.to_string())?; Ok(()) }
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
        if let Ok(entries) = fs::read_dir("/Volumes") { for e in entries.flatten() { if !e.file_name().to_string_lossy().starts_with("dmg.") && fs::canonicalize(e.path()).ok().as_deref()!=Some(Path::new("/")) { out.push(e.path().to_string_lossy().to_string()); } } }
        #[cfg(target_os = "linux")]
        if let Ok(entries) = fs::read_dir("/mnt") { for e in entries.flatten() { out.push(e.path().to_string_lossy().to_string()); } }
    }
    out
}

fn scan_path_inner(path: String, deep: bool) -> Result<ScanResult, String> {
    let p = PathBuf::from(&path);
    if !p.exists() { return Err(format!("The path does not exist: {path}")); }
    if !p.is_dir() { return Err(format!("Please choose a folder or drive, not a file: {path}")); }
    let started = Instant::now();
    let (mut files, mut folders, mut inaccessible) = (0,0,0);
    let root = scan_node(&p, &mut files, &mut folders, &mut inaccessible, &mut std::collections::HashSet::new(), None, deep, true);
    if CANCEL.load(Ordering::Relaxed) { return Err("Scan cancelled".into()); }
    Ok(ScanResult { timings: Default::default(), root, elapsed_ms: started.elapsed().as_millis(), files, folders, inaccessible })
}

fn cache_file(app: &tauri::AppHandle, path: &str) -> Result<PathBuf,String> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new(); path.hash(&mut h);
    let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?.join("scans-v3");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(format!("{:016x}.json", h.finish())))
}
#[tauri::command]
async fn load_scan(app: tauri::AppHandle, path: String) -> Option<ScanResult> {
    tauri::async_runtime::spawn_blocking(move || {
        let file = cache_file(&app, &path).ok()?;
        let result: ScanResult = serde_json::from_reader(std::io::BufReader::new(fs::File::open(file).ok()?)).ok()?;
        if result.root.path == path && Path::new(&path).exists() { Some(result) } else { None }
    }).await.ok().flatten()
}
#[tauri::command]
fn has_scan(app: tauri::AppHandle, path: String) -> bool { cache_file(&app, &path).map(|p| p.is_file()).unwrap_or(false) }
#[tauri::command]
async fn scan_path(app: tauri::AppHandle, path: String, deep: Option<bool>, full: Option<bool>) -> Result<ScanResult, String> {
    if let Ok(mut current) = CURRENT.lock() { *current = path.clone(); }
    CANCEL.store(false, Ordering::Relaxed); BYTES.store(0, Ordering::Relaxed); ALLOCATED.store(0, Ordering::Relaxed); FILES.store(0, Ordering::Relaxed); FOLDERS.store(0, Ordering::Relaxed);
    tauri::async_runtime::spawn_blocking(move || { let started = Instant::now(); phase("traversal"); let mut result = scan_path_inner(path.clone(), deep.unwrap_or(false))?; result.timings.insert("traversalMs".into(),started.elapsed().as_millis()); let stage=Instant::now(); phase("Recording history"); if !deep.unwrap_or(false) || full.unwrap_or(false) { if let Err(e)=extras::record(&app,&path,&result){eprintln!("History: {e}");} } result.timings.insert("recordHistoryMs".into(),stage.elapsed().as_millis()); let stage=Instant::now(); phase("Saving scan cache"); if let Ok(file) = cache_file(&app, &path).and_then(|f| if deep.unwrap_or(false) && !full.unwrap_or(false) { Err("Deep scans are not cached".into()) } else { Ok(f) }) { let tmp = file.with_extension("tmp"); if let Ok(f) = fs::File::create(&tmp) { if serde_json::to_writer(std::io::BufWriter::new(f), &result).is_ok() { let _ = fs::rename(&tmp, &file); } } } result.timings.insert("saveCacheMs".into(),stage.elapsed().as_millis()); result.elapsed_ms = started.elapsed().as_millis(); phase("Transferring scan result"); Ok(result) })
        .await.map_err(|e| format!("Scanner task failed: {e}"))?
}

#[tauri::command]
fn item_dates(path: String) -> Result<serde_json::Value, String> {
    let m = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    let stamp = |t: std::io::Result<std::time::SystemTime>| t.ok().and_then(|v| v.duration_since(std::time::UNIX_EPOCH).ok()).map(|v| v.as_secs());
    Ok(serde_json::json!({"created":stamp(m.created()),"accessed":stamp(m.accessed())}))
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
fn open_repository(releases: Option<bool>) -> Result<(), String> {
    let url = if releases.unwrap_or(false) { "https://github.com/calebketterer/SpaceLens/releases" } else { "https://github.com/calebketterer/SpaceLens" };
    #[cfg(target_os = "macos")]
    let result = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let result = std::process::Command::new("rundll32.exe").args(["url.dll,FileProtocolHandler", url]).spawn();
    #[cfg(target_os = "linux")]
    let result = std::process::Command::new("xdg-open").arg(url).spawn();
    result.map(|_| ()).map_err(|e| e.to_string())
}
#[tauri::command]
fn disk_capacity(path: String) -> Result<serde_json::Value, String> {
    let total = fs2::total_space(&path).map_err(|e| e.to_string())?;
    let free = fs2::available_space(&path).map_err(|e| e.to_string())?;
    Ok(serde_json::json!({"total":total,"free":free}))
}
#[tauri::command]
async fn resize_window(window: tauri::WebviewWindow, compact: bool, height: f64, animate: Option<bool>, center: Option<bool>) -> Result<(), String> {
    let (w,h,minw,minh) = if compact {(740.0,height,560.0,150.0)} else {(1100.0,720.0,760.0,520.0)};
    window.set_resizable(true).map_err(|e|e.to_string())?;
    window.set_min_size(Some(tauri::LogicalSize::new(560.0,150.0))).map_err(|e|e.to_string())?;
    let scale = window.scale_factor().map_err(|e|e.to_string())?;
    let from = window.inner_size().map_err(|e|e.to_string())?;
    let origin = window.outer_position().map_err(|e|e.to_string())?;
    // Center on the monitor containing the source window, using physical coordinates.
    let target = if center.unwrap_or(false) {
        window.current_monitor().ok().flatten().map(|monitor| {
            let pos = monitor.position();
            let size = monitor.size();
            tauri::PhysicalPosition::new(
                pos.x + ((size.width as f64 - w * scale) / 2.0).round() as i32,
                pos.y + ((size.height as f64 - h * scale) / 2.0).round() as i32,
            )
        })
    } else { None };
    // On Windows, move and resize in one native operation to avoid two
    // independent compositor updates for every animation frame.
    #[cfg(target_os="windows")]
    let outer = window.outer_size().map_err(|e|e.to_string())?;
    #[cfg(target_os="windows")]
    let hwnd = window.hwnd().map_err(|e|e.to_string())?.0 as isize;
    #[cfg(target_os="windows")]
    #[link(name="user32")]
    extern "system" { fn SetWindowPos(hwnd: isize, after: isize, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32; }
    let apply = |t: f64| -> Result<(), String> {
        let width = (from.width as f64+(w*scale-from.width as f64)*t).round() as u32;
        let height = (from.height as f64+(h*scale-from.height as f64)*t).round() as u32;
        let pos = target.as_ref().map(|p| tauri::PhysicalPosition::new(
            (origin.x as f64+(p.x as f64-origin.x as f64)*t).round() as i32,
            (origin.y as f64+(p.y as f64-origin.y as f64)*t).round() as i32));
        #[cfg(target_os="windows")]
        {
            let p = pos.as_ref().unwrap_or(&origin);
            let flags = 0x0004 | 0x0010 | if pos.is_none() { 0x0002 } else { 0 };
            let ow = (width as i64 + outer.width as i64 - from.width as i64).max(1) as i32;
            let oh = (height as i64 + outer.height as i64 - from.height as i64).max(1) as i32;
            if unsafe { SetWindowPos(hwnd, 0, p.x, p.y, ow, oh, flags) } != 0 { return Ok(()); }
        }
        window.set_size(tauri::PhysicalSize::new(width,height)).map_err(|e|e.to_string())?;
        if let Some(p) = pos { let _ = window.set_position(p); }
        Ok(())
    };
    let result = (|| -> Result<(), String> {
        if animate.unwrap_or(false) {
            let start = std::time::Instant::now();
            let duration = std::time::Duration::from_millis(320);
            loop {
                let t = (start.elapsed().as_secs_f64()/duration.as_secs_f64()).min(1.0);
                apply(t*t*(3.0-2.0*t))?;
                if t >= 1.0 { break; }
                std::thread::sleep(std::time::Duration::from_millis(12));
            }
        } else { apply(1.0)?; }
        Ok(())
    })();
    // Restore window constraints even if an animation frame failed.
    let minimum = window.set_min_size(Some(tauri::LogicalSize::new(minw,minh))).map_err(|e|e.to_string());
    let resizable = window.set_resizable(!compact).map_err(|e|e.to_string());
    result?;
    minimum?;
    resizable?;
    Ok(())
}
#[derive(Serialize)]
struct TrashResult { path: String, error: Option<String> }
#[tauri::command]
async fn trash_items(app: tauri::AppHandle, paths: Vec<String>) -> Result<Vec<TrashResult>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if let Ok(dir) = app.path().app_local_data_dir() { let _ = fs::remove_dir_all(dir.join("scans-v3")); }
        paths.into_iter().map(|path| {
            let p = Path::new(&path);
            let result = (|| -> Result<(), String> {
                if !p.is_absolute() || p.parent().is_none() || p.components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::CurDir)) { return Err("Unsafe path".into()); }
                if p.ancestors().any(system_folder) || (cfg!(windows) && p.ancestors().any(|a| node_name(a).eq_ignore_ascii_case("$Recycle.Bin"))) { return Err("Protected operating system directory".into()); }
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
        #[cfg(windows)]
        if let Some(window) = _app.get_webview_window("main") { if let Ok(icon) = tauri::image::Image::from_bytes(include_bytes!("../../src/assets/windows-icon.png")) { let _ = window.set_icon(icon); } }
        Ok(())
    }).invoke_handler(tauri::generate_handler![full_disk_access, review_permissions, privacy_settings, home_path, locations, item_dates, scan_path, load_scan, has_scan, reveal_path, open_repository, choose_folder, cancel_scan, scan_progress, disk_capacity, resize_window, trash_items, dock::scan_indicator, extras::estimated_history, extras::scan_history, extras::clear_history, extras::clear_scan_cache])
        .run(tauri::generate_context!()).expect("error while running SpaceLens");
}
