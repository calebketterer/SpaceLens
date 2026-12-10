use super::*;
use std::io::{BufReader, Write};
use std::collections::BTreeMap;
#[derive(Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Snapshot { time:u64, size:u64, #[serde(default)] disk_used:Option<u64>, files:u64, folders:u64, entries:BTreeMap<String,u64>, #[serde(default)] items:Option<BTreeMap<String,(u64,bool)>>, #[serde(default)] gaps:Option<Vec<String>>, #[serde(default)] changes:Option<Vec<(String,i128,bool)>> }
fn history_file(app:&tauri::AppHandle,path:&str)->Result<PathBuf,String>{let p=cache_file(app,path)?;let dir=p.parent().unwrap().parent().unwrap().join("history-v1");fs::create_dir_all(&dir).map_err(|e|e.to_string())?;Ok(dir.join(p.file_name().unwrap()))}
fn read_history(p:&Path)->Vec<Snapshot>{fs::File::open(p).ok().and_then(|f|serde_json::from_reader(BufReader::new(f)).ok()).unwrap_or_default()}
pub fn record(app:&tauri::AppHandle,path:&str,result:&ScanResult)->Result<(),String>{let p=history_file(app,path)?;let mut list=read_history(&p);let mut entries=BTreeMap::new();for c in &result.root.children{if !c.name.ends_with("(not scanned)"){entries.insert(c.path.clone(),c.size);}}let mut gaps=Vec::new(); if result.root.incomplete { gaps.push(result.root.path.clone()); } let mut items=BTreeMap::new(); let mut stack:Vec<&FsNode>=result.root.children.iter().collect(); while let Some(n)=stack.pop(){if n.incomplete || n.protected || n.name.ends_with("(not scanned)"){gaps.push(n.path.clone());continue;} let folder=n.is_dir && !application_folder(Path::new(&n.path)); items.insert(n.path.clone(),(n.size,folder)); if folder {stack.extend(n.children.iter());}} list.push(Snapshot{time:std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs(),size:result.root.size,disk_used:if locations().iter().any(|root|root==path){disk_capacity(path.to_string()).ok().and_then(|v|Some(v.get("total")?.as_u64()?.saturating_sub(v.get("free")?.as_u64()?)))}else{None},files:result.files,folders:result.folders,entries,items:Some(items),gaps:Some(gaps),changes:None});for i in 1..list.len(){if list[i].changes.as_ref().map_or(true,|v|v.is_empty()){let changes=compare(&list[i-1],&list[i]);list[i].changes=Some(changes);}}let summary=merged_summary(&p,&list);if list.len()>20{list.drain(..list.len()-20);}let tmp=p.with_extension("tmp");let mut f=std::io::BufWriter::new(fs::File::create(&tmp).map_err(|e|e.to_string())?);serde_json::to_writer(&mut f,&list).map_err(|e|e.to_string())?;f.flush().map_err(|e|e.to_string())?;drop(f);fs::rename(tmp,&p).map_err(|e|e.to_string())?;write_summary(&p,&summary)?;let _=fs::write(p.with_extension("repair-v1"),b"1");Ok(())}
fn gap_index(gaps:&[String])->(std::collections::HashSet<PathBuf>,std::collections::HashSet<PathBuf>){let mut roots=std::collections::HashSet::new();let mut parents=std::collections::HashSet::new();for g in gaps{let p=Path::new(g);roots.insert(p.to_path_buf());parents.extend(p.ancestors().map(Path::to_path_buf));}(roots,parents)}
fn uncertain(p:&str,gaps:&(std::collections::HashSet<PathBuf>,std::collections::HashSet<PathBuf>))->bool {let p=Path::new(p);gaps.1.contains(p)||p.ancestors().any(|a|gaps.0.contains(a))}
fn compare(prev:&Snapshot,s:&Snapshot)->Vec<(String,i128,bool)>{let mut changes=Vec::new();
 if let (Some(a),Some(b),Some(ag),Some(bg))=(&prev.items,&s.items,&prev.gaps,&s.gaps){let ag=gap_index(ag);let bg=gap_index(bg);for (p,(size,folder)) in a{if uncertain(p,&bg)||uncertain(p,&ag){continue;} let d=b.get(p).map(|v|v.0).unwrap_or(0) as i128-*size as i128;if d!=0{changes.push((p.clone(),d,*folder));}}for(p,(size,folder))in b{if !uncertain(p,&ag)&&!uncertain(p,&bg)&&!a.contains_key(p)&&*size>0{changes.push((p.clone(),*size as i128,*folder));}}}
 changes
}
fn summarize(list:&[Snapshot])->serde_json::Value{let mut output=Vec::new();for (i,s) in list.iter().enumerate(){let changes=if i==0{Vec::new()}else{s.changes.clone().filter(|v|!v.is_empty()).unwrap_or_else(||compare(&list[i-1],s))};output.push(serde_json::json!({"time":s.time,"size":s.size,"diskUsed":s.disk_used,"files":s.files,"folders":s.folders,"entries":s.entries,"changes":changes}));}serde_json::Value::Array(output)}
fn merged_summary(p:&Path,list:&[Snapshot])->serde_json::Value {
 let mut rows=BTreeMap::<u64,serde_json::Value>::new();
 if let Ok(f)=fs::File::open(p.with_extension("summary.json")){if let Ok(old)=serde_json::from_reader::<_,Vec<serde_json::Value>>(BufReader::new(f)){for row in old{if let Some(t)=row.get("time").and_then(|v|v.as_u64()){rows.insert(t,row);}}}}
 if let serde_json::Value::Array(new)=summarize(list){for (i,row) in new.into_iter().enumerate(){if let Some(t)=row.get("time").and_then(|v|v.as_u64()){if let Some(old)=rows.get(&t){if i==0 || (row.get("changes").and_then(|v|v.as_array()).map_or(true,|v|v.is_empty()) && old.get("changes").and_then(|v|v.as_array()).map_or(false,|v|!v.is_empty())){continue;}}rows.insert(t,row);}}}
 serde_json::Value::Array(rows.into_values().collect())
}
fn write_summary(p:&Path,value:&serde_json::Value)->Result<(),String>{let dest=p.with_extension("summary.json");let tmp=p.with_extension("summary.tmp");let mut f=std::io::BufWriter::new(fs::File::create(&tmp).map_err(|e|e.to_string())?);serde_json::to_writer(&mut f,value).map_err(|e|e.to_string())?;f.flush().map_err(|e|e.to_string())?;drop(f);fs::rename(tmp,dest).map_err(|e|e.to_string())}
#[tauri::command]
pub async fn scan_history(app:tauri::AppHandle,path:String)->Result<serde_json::Value,String>{
 tauri::async_runtime::spawn_blocking(move || {
 let p=history_file(&app,&path)?;let summary=p.with_extension("summary.json");
 if let (Ok(a),Ok(b))=(fs::metadata(&p).and_then(|m|m.modified()),fs::metadata(&summary).and_then(|m|m.modified())){if p.with_extension("repair-v1").exists() && b>=a && fs::metadata(&summary).map(|m|m.len()).unwrap_or(0)>0{if let Ok(f)=fs::File::open(&summary){if let Ok(value)=serde_json::from_reader(BufReader::new(f)){return Ok(value);}}}}
 let list=read_history(&p);let value=merged_summary(&p,&list);Ok(value)
 }).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub fn clear_history(app:tauri::AppHandle,path:String)->Result<(),String>{let p=history_file(&app,&path)?;if p.exists(){fs::remove_file(&p).map_err(|e|e.to_string())?;}let summary=p.with_extension("summary.json");if summary.exists(){fs::remove_file(summary).map_err(|e|e.to_string())?;}Ok(())}
#[tauri::command]
pub fn clear_scan_cache(app:tauri::AppHandle)->Result<(),String>{let p=app.path().app_local_data_dir().map_err(|e|e.to_string())?.join("scans-v3");if p.exists(){fs::remove_dir_all(p).map_err(|e|e.to_string())?;}Ok(())}
#[tauri::command]
pub async fn estimated_history(app:tauri::AppHandle, paths: Vec<(String,u64)>) -> Result<serde_json::Value,String> {
    tauri::async_runtime::spawn_blocking(move || {
        use tauri::Emitter; let count=paths.len().max(1); let mut buckets=BTreeMap::<u64,u64>::new(); let mut unknown=0u64; let mut dated=Vec::new();
        for (i,(path,size)) in paths.into_iter().enumerate() { if i%1024==0 { let _=app.emit("history-progress",100*i/count); } match fs::symlink_metadata(&path).and_then(|m|m.created()).ok().and_then(|t|t.duration_since(std::time::UNIX_EPOCH).ok()) { Some(t) if t.as_secs()>0=>{let day=t.as_secs()/3600*3600;dated.push((path,t.as_secs(),size));let v=buckets.entry(day).or_default();*v=v.saturating_add(size);},_=>unknown=unknown.saturating_add(size) } }
        let mut total=0u64;let points:Vec<_>=buckets.into_iter().map(|(time,size)|{total=total.saturating_add(size);serde_json::json!({"time":time,"size":total})}).collect();serde_json::json!({"points":points,"unknown":unknown,"dated":dated})
    }).await.map_err(|e|e.to_string())
}
