import {useEffect,useState} from 'react';
import {invoke,isTauri} from '@tauri-apps/api/core';
import type {Metric} from './model';
interface Sample{id:string;at:number;metrics:Metric[]}
const stamp=(at:number)=>new Date(at*1000).toLocaleString('zh-CN',{month:'numeric',day:'numeric',hour:'2-digit',minute:'2-digit'});
export function HistoryChart({id,updated}:{id:string;updated:string}){
 const [samples,setSamples]=useState<Sample[]>([]),[days,setDays]=useState(7),[error,setError]=useState(''),[loading,setLoading]=useState(true);
 useEffect(()=>{let alive=true;setLoading(true);setError('');if(!isTauri()){setLoading(false);return;}invoke<Sample[]>('get_history',{id}).then(s=>{if(alive)setSamples(s);}).catch(()=>{if(alive)setError('历史读取失败，请检查本地文件权限。');}).finally(()=>{if(alive)setLoading(false);});return()=>{alive=false;};},[id,updated]);
 const end=Date.now()/1000,start=end-days*86400,visible=samples.filter(s=>s.at>=start),series=new Map<string,Metric>();
 visible.forEach(s=>s.metrics.forEach(m=>{if(!m.label.includes('累计用量'))series.set(m.label+'|'+m.unit,m);}));
 return <section className="history-chart"><div className="history-heading"><b>额度曲线</b><select aria-label="历史时间范围" value={days} onChange={e=>setDays(+e.target.value)}>{[1,7,30,60].map(d=><option key={d} value={d}>{d===1?'24 小时':d+' 天'}</option>)}</select></div>{loading?<p>正在读取历史…</p>:error?<p role="alert">{error}</p>:visible.length===0?<p>暂无采样记录。首次成功更新后开始记录，不补造历史。</p>:Array.from(series.entries()).map(([key,metric])=>{
 const points=visible.flatMap(s=>{const m=s.metrics.find(m=>m.label+'|'+m.unit===key);return m?[{at:s.at,value:m.remaining}]:[];});
 const min=metric.unit==='%'?0:Math.min(0,...points.map(p=>p.value)),max=metric.unit==='%'?100:Math.max(1,...points.map(p=>p.value));
 // Keep chronological buckets' extrema so short dips survive downsampling.
 const buckets=new Map<number,typeof points>();points.forEach(p=>{const i=Math.floor((p.at-start)/(end-start)*120);buckets.set(i,[...(buckets.get(i)||[]),p]);});
 const shown=Array.from(buckets.values()).flatMap(b=>{const low=b.reduce((a,c)=>a.value<c.value?a:c),high=b.reduce((a,c)=>a.value>c.value?a:c);return Array.from(new Set([b[0],low,high,b[b.length-1]])).sort((a,c)=>a.at-c.at);});
 const x=(at:number)=>30+(at-start)/(end-start)*250,y=(value:number)=>85-(value-min)/(max-min)*65;
 let path='';shown.forEach((p,i)=>{path+=(i===0||p.at-shown[i-1].at>1800?'M':'L')+x(p.at).toFixed(1)+','+y(p.value).toFixed(1)+' ';});
 return <div className="history-series" key={key}><div><span>{metric.label}</span><small>{metric.unit} · {points.length} 条</small></div><svg viewBox="0 0 290 108" role="img" aria-label={metric.label+'历史剩余额度曲线'}><line x1="30" y1="20" x2="280" y2="20"/><line x1="30" y1="85" x2="280" y2="85"/><text x="1" y="23">{max.toFixed(max<10?2:0)}</text><text x="1" y="88">{min.toFixed(0)}</text><path d={path}/>{shown.map((p,i)=><circle key={i} cx={x(p.at)} cy={y(p.value)} r="2"><title>{stamp(p.at)+' · '+p.value.toFixed(2)+' '+metric.unit}</title></circle>)}<text x="30" y="103">{stamp(start)}</text><text x="280" y="103" textAnchor="end">现在</text></svg></div>;
 })}<p>保留最近 60 天 · 断线不补点 · 以数据来源时间记录{visible.length===1?' · 仅一个采样点，后续更新后形成曲线':''}</p></section>;
}