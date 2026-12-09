mod balances;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs::File, io::{Read, Seek, SeekFrom}, path::PathBuf};

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Account { pub id: String, pub name: String, pub provider: String, pub port: Option<u16>, pub region: Option<String>, pub remaining: Option<f64>, pub total: Option<f64>, pub unit: Option<String>, pub reset: Option<String> }
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all="camelCase")]
pub struct Metric { pub label: String, pub remaining: f64, pub total: Option<f64>, pub unit: String, pub reset: Option<String> }
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Snapshot { pub id: String, pub metrics: Vec<Metric>, pub source: String, pub observed_at: String, pub note: Option<String> }
fn metric(label: &str, remaining: f64, total: Option<f64>, unit: &str, reset: Option<String>) -> Metric { Metric {label:label.into(),remaining,total,unit:unit.into(),reset} }
fn number(v: &Value) -> Option<f64> { v.as_f64().or_else(||v.as_str()?.parse().ok()).filter(|n|n.is_finite()) }
pub fn codex_metrics(v: &Value) -> Vec<Metric> {
    ["primary", "secondary"].iter().filter_map(|key| {
        let w=&v[*key]; let used=number(&w["used_percent"])?;
        let mins=w["window_minutes"].as_u64().unwrap_or(0);
        let label=if mins==10080 {"每周额度".to_string()} else if mins==300 {"5 小时额度".to_string()} else {format!("{} 分钟额度",mins)};
        let reset=w["resets_at"].as_i64().and_then(|t|chrono::DateTime::from_timestamp(t,0)).map(|d|d.to_rfc3339());
        Some(metric(&label,(100.-used).clamp(0.,100.),Some(100.),"%",reset))
    }).collect()
}
fn codex(a: &Account) -> Result<Snapshot,String> {
    let home=std::env::var_os("CODEX_HOME").map(PathBuf::from).unwrap_or_else(||PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join(".codex"));
    let mut files:Vec<_>=walkdir::WalkDir::new(home.join("sessions")).into_iter().filter_map(Result::ok).filter(|e|e.path().extension().is_some_and(|e|e=="jsonl")).filter_map(|e|Some((e.metadata().ok()?.modified().ok()?,e.into_path()))).collect();
    files.sort_by(|a,b|b.0.cmp(&a.0));
    let mut latest:Option<(String,Value)>=None;
    for (_,path) in files.into_iter().take(32) {
        let Ok(mut f)=File::open(path) else {continue};
        let len=f.metadata().map(|m|m.len()).unwrap_or(0); let start=len.saturating_sub(2*1024*1024);
        let _=f.seek(SeekFrom::Start(start)); let mut bytes=Vec::new(); if f.read_to_end(&mut bytes).is_err(){continue;}
        for line in String::from_utf8_lossy(&bytes).lines().rev() {
            if !line.contains("token_count"){continue;}
            let Ok(v)=serde_json::from_str::<Value>(line) else {continue};
            if v["payload"]["type"]!="token_count" {continue;}
            if codex_metrics(&v["payload"]["rate_limits"]).is_empty(){continue;}
            let time=v["timestamp"].as_str().unwrap_or("").to_string();
            if latest.as_ref().is_none_or(|(t,_)|time>*t){latest=Some((time,v));} break;
        }
    }
    let (time,v)=latest.ok_or("未找到 Codex 额度记录。请先在本机使用 Codex；部分客户端不会写入额度。")?;
    let mut metrics=codex_metrics(&v["payload"]["rate_limits"]);
    if let Some(tokens)=number(&v["payload"]["info"]["total_token_usage"]["total_tokens"]){metrics.push(metric("最近会话累计用量",tokens,None,"tokens",None));}
    Ok(Snapshot{id:a.id.clone(),metrics,source:"Codex 本地额度快照".into(),observed_at:time,note:Some("来自最近会话，非实时账户查询；重置后需新的额度记录。".into())})
}
pub fn kimi_metrics(v: &Value) -> Vec<Metric> {
    [("limit5h","5 小时额度"),("limit7d","每周额度"),("monthTotal","月度总额度"),("monthCode","月度代码额度")].iter().filter_map(|(key,label)| {
        let snake=match *key {"limit5h"=>"limit_5h","limit7d"=>"limit_7d","monthTotal"=>"month_total",_=>"month_code"};
        let w=v["usages"].get(*key).or_else(||v["usages"].get(snake))?; let ratio=number(&w["usedRatio"]).or_else(||number(&w["used_ratio"]))?;
        Some(metric(label,(100.-ratio*100.).clamp(0.,100.),Some(100.),"%",w["resetAt"].as_str().or_else(||w["reset_time"].as_str()).map(String::from)))
    }).collect()
}
pub fn kimi_direct_metrics(v:&Value)->Vec<Metric>{
    let mut metrics=kimi_metrics(v);
    let mut add_counter=|label:&str,w:&Value|{
        let Some(total)=number(&w["limit"]).filter(|t|*t>0.) else{return;};
        let Some(remaining)=number(&w["remaining"]).or_else(||number(&w["used"]).map(|u|total-u)) else{return;};
        let pct=(remaining/total*100.).clamp(0.,100.);
        let reset=w["resetTime"].as_str().or_else(||w["reset_time"].as_str()).map(String::from);
        if let Some(existing)=metrics.iter_mut().find(|m|m.label==label || reset.as_ref().zip(m.reset.as_ref()).is_some_and(|(a,b)|{match (chrono::DateTime::parse_from_rfc3339(a),chrono::DateTime::parse_from_rfc3339(b)){(Ok(a),Ok(b))=>(a.timestamp()-b.timestamp()).abs()<120,_=>false}})){existing.remaining=existing.remaining.min(pct);if reset.is_some(){existing.reset=reset;}}
        else{metrics.push(metric(label,pct,Some(100.),"%",reset));}
    };
    add_counter("套餐主额度",&v["usage"]);
    if let Some(limits)=v["limits"].as_array(){for limit in limits{let duration=number(&limit["window"]["duration"]).unwrap_or(0.);let label=if duration==300.{"5 小时额度"}else if duration==10080.{"每周额度"}else{"其他周期额度"};add_counter(label,&limit["detail"]);}}
    metrics
}
pub async fn fetch(a: Account) -> Result<Snapshot,String> {
    if a.provider=="codex" {return tauri::async_runtime::spawn_blocking(move||codex(&a)).await.map_err(|_|"读取任务失败".to_string())?;}
    let now=chrono::Utc::now().to_rfc3339();
    if a.provider=="manual" {
        return Ok(Snapshot{id:a.id,metrics:vec![metric("手动剩余额度",a.remaining.unwrap_or(0.),a.total,a.unit.as_deref().unwrap_or("tokens"),a.reset)],source:"手动录入".into(),observed_at:now,note:Some("手动数据不会自动扣减，请按实际用量更新。".into())});
    }
    if a.provider=="kimi" && a.region.is_none(){return Err("请重新配置 Kimi Code API Key 和地区".into());}
    let key=keyring::Entry::new("TokenLeft",&a.id).map_err(|_|"无法访问凭据管理器")?.get_password().map_err(|_|"请在账户设置中保存凭据")?;
    let url=if let Some(endpoint)=balances::endpoint(&a.provider){endpoint.to_string()}else{match a.provider.as_str(){"deepseek"=>"https://api.deepseek.com/user/balance".to_string(),"kimi"=>if a.region.as_deref()==Some("global"){"https://api.kimi.ai/coding/v1/usages".into()}else{"https://api.kimi.com/coding/v1/usages".into()},_=>return Err("不支持的平台".into())}};
    let client=reqwest::Client::builder().timeout(std::time::Duration::from_secs(15)).redirect(reqwest::redirect::Policy::none()).build().map_err(|_|"无法初始化网络")?;
    let request=client.get(url).header("User-Agent","TokenLeft/0.1.0");
    let request=if ["zhipu","zai"].contains(&a.provider.as_str()){request.header("Authorization",key)}else{request.bearer_auth(key)};
    let response=request.send().await.map_err(|_|"连接失败，请检查网络")?;
    let status=response.status(); if !status.is_success(){return Err(format!("查询失败（HTTP {}），请检查凭据与服务状态",status.as_u16()));}
    let v:Value=response.json().await.map_err(|_|"服务返回了无法识别的数据")?;
    if balances::endpoint(&a.provider).is_some(){let metrics=balances::parse(&a.provider,&v)?;return Ok(Snapshot{id:a.id,metrics,source:format!("{} API 余额",a.provider),observed_at:now,note:None});}
    let (metrics,source)=if a.provider=="deepseek" {
        let metrics=v["balance_infos"].as_array().ok_or("余额数据格式不匹配")?.iter().filter_map(|b|Some(metric("API 可用余额",number(&b["total_balance"])?,None,b["currency"].as_str()?,None))).collect();
        (metrics,"DeepSeek 官方余额接口")
    } else {
        let q=v.get("data").unwrap_or(&v);let q=q.get("quota").unwrap_or(q);
        (kimi_direct_metrics(q),"Kimi Code API")
    };
    if metrics.is_empty(){return Err("接口没有返回可展示的额度".into());}
    Ok(Snapshot{id:a.id,metrics,source:source.into(),observed_at:now,note:None})
}

#[cfg(test)]
mod tests {
    #[test] fn kimi_merges_matching_windows(){
        let v=serde_json::json!({"usages":{"limit_7d":{"used_ratio":0.0,"reset_time":"2026-12-16T17:02:00Z"},"limit_5h":{"used_ratio":0.0}},"usage":{"limit":"100","used":"25","resetTime":"2026-12-16T17:02:30Z"},"limits":[{"window":{"duration":300},"detail":{"limit":"100","remaining":"60"}}]});
        let m=kimi_direct_metrics(&v);assert_eq!(m.len(),2);assert_eq!(m[0].remaining,60.);assert_eq!(m[1].remaining,75.);assert!(m.iter().all(|m|!m.label.contains('?')));
    }
    #[test] fn kimi_direct_formats(){
        let v=serde_json::json!({"usage":{"limit":"100","used":"75"},"limits":[{"window":{"duration":300},"detail":{"limit":"100","remaining":"40"}}]});
        let m=kimi_direct_metrics(&v);assert_eq!(m.len(),2);assert_eq!(m[0].remaining,25.);assert_eq!(m[1].remaining,40.);
        let v=serde_json::json!({"usages":{"limit_7d":{"used_ratio":0.3,"reset_time":"2026-12-12T00:00:00Z"}}});
        let m=kimi_direct_metrics(&v);assert_eq!(m[0].remaining,70.);assert!(m[0].reset.is_some());
        assert!(kimi_direct_metrics(&serde_json::json!({})).is_empty());
    }
    use super::*;
    #[test] fn codex_handles_missing_window_and_actual_duration(){let v=serde_json::json!({"primary":{"used_percent":1.0,"window_minutes":10080,"resets_at":1794379176},"secondary":null});let m=codex_metrics(&v);assert_eq!(m.len(),1);assert_eq!(m[0].remaining,99.);assert_eq!(m[0].label,"每周额度");}
    #[test] fn kimi_ratio_and_absent_windows(){let v=serde_json::json!({"usages":{"limit5h":{"usedRatio":0.75},"monthCode":{"usedRatio":1.2}}});let m=kimi_metrics(&v);assert_eq!(m[0].remaining,25.);assert_eq!(m[1].remaining,0.);assert_eq!(m.len(),2);}
}
