use std::{fs::{self,OpenOptions},io::{BufRead,BufReader,Write},sync::Mutex};
use serde::{Serialize,Deserialize};
use tauri::Manager;
use crate::providers::{Metric,Snapshot};
static HISTORY_LOCK:Mutex<()>=Mutex::new(());
const DAYS:i64=60;
#[derive(Serialize,Deserialize,Clone)]
#[serde(rename_all="camelCase")]
pub struct Sample {pub id:String,pub at:i64,pub metrics:Vec<Metric>}
fn retained(at:i64,now:i64)->bool{at>=now-DAYS*86400&&at<=now}
fn cleanup(dir:&std::path::Path,now:i64)->Result<(),String>{
 for entry in fs::read_dir(dir).map_err(|e|e.to_string())?{let entry=entry.map_err(|e|e.to_string())?;let name=entry.file_name();let name=name.to_string_lossy();if let Some(day)=name.strip_suffix(".jsonl").and_then(|d|chrono::NaiveDate::parse_from_str(d,"%Y-%m-%d").ok()){if day<chrono::DateTime::from_timestamp(now-DAYS*86400,0).unwrap().date_naive(){fs::remove_file(entry.path()).map_err(|e|e.to_string())?;}}}Ok(())
}
pub fn record(app:&tauri::AppHandle,s:&Snapshot)->Result<(),String>{
 let _guard=HISTORY_LOCK.lock().map_err(|_|"History lock unavailable")?;
 let dir=app.path().app_data_dir().map_err(|e|e.to_string())?.join("history");fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
 let now=chrono::Utc::now();cleanup(&dir,now.timestamp())?;
 let at=chrono::DateTime::parse_from_rfc3339(&s.observed_at).map_err(|e|e.to_string())?.timestamp();
 if !retained(at,now.timestamp()){return Ok(());}
 let sample=Sample{id:s.id.clone(),at,metrics:s.metrics.clone()};
 let mut file=OpenOptions::new().create(true).append(true).open(dir.join(format!("{}.jsonl",now.format("%Y-%m-%d")))).map_err(|e|e.to_string())?;
 serde_json::to_writer(&mut file,&sample).map_err(|e|e.to_string())?;file.write_all(b"\n").map_err(|e|e.to_string())
}
pub fn read(app:&tauri::AppHandle,id:&str)->Result<Vec<Sample>,String>{
 let _guard=HISTORY_LOCK.lock().map_err(|_|"History lock unavailable")?;
 let dir=app.path().app_data_dir().map_err(|e|e.to_string())?.join("history");if !dir.exists(){return Ok(vec![]);}
 let now=chrono::Utc::now().timestamp();cleanup(&dir,now)?;let mut samples=Vec::new();
 for entry in fs::read_dir(dir).map_err(|e|e.to_string())?{let path=entry.map_err(|e|e.to_string())?.path();if path.extension().is_none_or(|e|e!="jsonl"){continue;}
 let file=fs::File::open(path).map_err(|e|e.to_string())?;for line in BufReader::new(file).lines(){let line=line.map_err(|e|e.to_string())?;if let Ok(s)=serde_json::from_str::<Sample>(&line){if s.id==id&&retained(s.at,now){samples.push(s);}}}}
 samples.sort_by_key(|s|s.at);samples.dedup_by_key(|s|s.at);Ok(samples)
}
#[cfg(test)] mod tests{use super::*;#[test]fn retention_boundary(){let now=2000000000;assert!(retained(now-60*86400,now));assert!(!retained(now-60*86400-1,now));assert!(!retained(now+1,now));}}