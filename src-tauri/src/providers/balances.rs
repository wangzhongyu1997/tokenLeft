use serde_json::Value;
use super::{Metric,metric,number};
pub fn endpoint(provider:&str)->Option<&'static str>{Some(match provider{
 "openrouter"=>"https://openrouter.ai/api/v1/credits",
 "siliconflow"=>"https://api.siliconflow.cn/v1/user/info",
 "stepfun"=>"https://api.stepfun.com/v1/accounts",
 "novita"=>"https://api.novita.ai/v3/user/balance",
 "zhipu"=>"https://open.bigmodel.cn/api/biz/account/query-customer-account-report",
 "zai"=>"https://api.z.ai/api/biz/account/query-customer-account-report",
 "mimo"=>"https://api.xiaomimimo.com/v1/platform/balance",
 _=>return None})}
pub fn parse(provider:&str,v:&Value)->Result<Vec<Metric>,String>{
 if v["success"]==false || v["status"]==false{return Err("平台未返回有效余额".into());}
 let d=v.get("data").unwrap_or(v);
 let (remaining,unit)=match provider{
 "openrouter"=>(number(&d["total_credits"]).zip(number(&d["total_usage"])).map(|(a,b)|a-b),"USD"),
 "siliconflow"=>(number(&d["totalBalance"]),"CNY"),
 "stepfun"=>(number(&v["balance"]),"CNY"),
 "novita"=>(number(&v["availableBalance"]).map(|n|n/10000.),"USD"),
 "zhipu"|"zai"=>(number(&d["availableBalance"]).or_else(||number(&d["balance"])),if provider=="zhipu"{"CNY"}else{"USD"}),
 "mimo"=>{let metrics:Vec<_>=v["balance_infos"].as_array().into_iter().flatten().filter_map(|b|{let amount=number(&b["total_available"])?-number(&b["frozen_balance"])?;Some(metric("API 可用余额",amount,None,b["currency"].as_str()?,None))}).collect();return if metrics.is_empty(){Err("余额字段缺失，未推测剩余量".into())}else{Ok(metrics)};},
 _=>return Err("不支持的平台".into())};
 let remaining=remaining.filter(|n|n.is_finite()).ok_or("余额字段缺失，未推测剩余量")?;
 Ok(vec![metric("API 可用余额",remaining,None,unit,None)])
}
#[cfg(test)] mod tests{use super::*;#[test]fn balances_and_missing_fields(){assert_eq!(parse("openrouter",&serde_json::json!({"data":{"total_credits":20,"total_usage":5}})).unwrap()[0].remaining,15.);assert_eq!(parse("novita",&serde_json::json!({"availableBalance":"12345"})).unwrap()[0].remaining,1.2345);assert!(parse("siliconflow",&serde_json::json!({"data":{}})).is_err());assert!(parse("zhipu",&serde_json::json!({"success":false,"data":{"balance":100}})).is_err());assert_eq!(parse("stepfun",&serde_json::json!({"balance":"0"})).unwrap()[0].remaining,0.);}}
