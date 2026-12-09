use super::*;
use std::io::{BufReader, Write};
use std::collections::BTreeMap;
#[derive(Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Snapshot { time:u64, size:u64, files:u64, folders:u64, entries:BTreeMap<String,u64>, #[serde(default)] items:Option<BTreeMap<String,(u64,bool)>> }
fn history_file(app:&tauri::AppHandle,path:&str)->Result<PathBuf,String>{let p=cache_file(app,path)?;let dir=p.parent().unwrap().parent().unwrap().join("history-v1");fs::create_dir_all(&dir).map_err(|e|e.to_string())?;Ok(dir.join(p.file_name().unwrap()))}
fn read_history(p:&Path)->Vec<Snapshot>{fs::File::open(p).ok().and_then(|f|serde_json::from_reader(BufReader::new(f)).ok()).unwrap_or_default()}
pub fn record(app:&tauri::AppHandle,path:&str,result:&ScanResult)->Result<(),String>{let p=history_file(app,path)?;let mut list=read_history(&p);let mut entries=BTreeMap::new();for c in &result.root.children{if !c.name.ends_with("(not scanned)"){entries.insert(c.path.clone(),c.size);}}let mut items=BTreeMap::new(); let mut stack:Vec<&FsNode>=result.root.children.iter().collect(); while let Some(n)=stack.pop(){if n.protected || n.name.ends_with("(not scanned)"){continue;} let folder=n.is_dir && !application_folder(Path::new(&n.path)); items.insert(n.path.clone(),(n.size,folder)); if folder {stack.extend(n.children.iter());}} list.push(Snapshot{time:std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs(),size:result.root.size,files:result.files,folders:result.folders,entries,items:Some(items)});if list.len()>20{list.drain(..list.len()-20);}let mut f=std::io::BufWriter::new(fs::File::create(&p).map_err(|e|e.to_string())?);serde_json::to_writer(&mut f,&list).map_err(|e|e.to_string())?;f.flush().map_err(|e|e.to_string())}
#[tauri::command]
pub async fn scan_history(app:tauri::AppHandle,path:String)->Result<serde_json::Value,String>{
 tauri::async_runtime::spawn_blocking(move || {
 let list=read_history(&history_file(&app,&path)?);let mut output=Vec::new();
 for (i,s) in list.iter().enumerate(){let mut changes=Vec::new();if i>0{let prev=&list[i-1];
 if let (Some(a),Some(b))=(&prev.items,&s.items){for (p,(size,folder)) in a{let d=b.get(p).map(|v|v.0).unwrap_or(0) as i128-*size as i128;if d!=0{changes.push((p.clone(),d,*folder));}}for(p,(size,folder))in b{if !a.contains_key(p)&&*size>0{changes.push((p.clone(),*size as i128,*folder));}}}
 else {for(p,size)in &prev.entries{let d=s.entries.get(p).copied().unwrap_or(0) as i128-*size as i128;if d!=0{changes.push((p.clone(),d,true));}}for(p,size)in &s.entries{if !prev.entries.contains_key(p){changes.push((p.clone(),*size as i128,true));}}}}
 output.push(serde_json::json!({"time":s.time,"size":s.size,"files":s.files,"folders":s.folders,"entries":s.entries,"changes":changes}));}
 Ok(serde_json::Value::Array(output))
 }).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub fn clear_history(app:tauri::AppHandle,path:String)->Result<(),String>{let p=history_file(&app,&path)?;if p.exists(){fs::remove_file(p).map_err(|e|e.to_string())?;}Ok(())}
#[tauri::command]
pub fn clear_scan_cache(app:tauri::AppHandle)->Result<(),String>{let p=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("scans-v3");if p.exists(){fs::remove_dir_all(p).map_err(|e|e.to_string())?;}Ok(())}
#[tauri::command]
pub async fn estimated_history(app:tauri::AppHandle, paths: Vec<(String,u64)>) -> Result<serde_json::Value,String> {
    tauri::async_runtime::spawn_blocking(move || {
        use tauri::Emitter; let count=paths.len().max(1); let mut buckets=BTreeMap::<u64,u64>::new(); let mut unknown=0u64; let mut dated=Vec::new();
        for (i,(path,size)) in paths.into_iter().enumerate() { if i%1024==0 { let _=app.emit("history-progress",100*i/count); } match fs::symlink_metadata(&path).and_then(|m|m.created()).ok().and_then(|t|t.duration_since(std::time::UNIX_EPOCH).ok()) { Some(t) if t.as_secs()>0=>{let day=t.as_secs()/86400*86400;dated.push((path,t.as_secs(),size));let v=buckets.entry(day).or_default();*v=v.saturating_add(size);},_=>unknown=unknown.saturating_add(size) } }
        let mut total=0u64;let points:Vec<_>=buckets.into_iter().map(|(time,size)|{total=total.saturating_add(size);serde_json::json!({"time":time,"size":total})}).collect();serde_json::json!({"points":points,"unknown":unknown,"dated":dated})
    }).await.map_err(|e|e.to_string())
}
