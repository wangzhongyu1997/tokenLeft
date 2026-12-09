export interface Account {id:string;name:string;provider:string;port?:number;region?:string;remaining?:number;total?:number;unit?:string;reset?:string}
export interface Config {theme:string;opacity:number;accounts:Account[];interval:number;dock:boolean;pinned:boolean;shortcut:string;yellow:number;red:number;moneyYellow:number;moneyRed:number;position?:[number,number]}
export interface Metric {label:string;remaining:number;total?:number;unit:string;reset?:string}
export interface Snapshot {id:string;metrics:Metric[];source:string;observedAt:string;note?:string}
export interface RecordState {snapshot?:Snapshot;error?:string;failures:number;next:number;loading?:boolean}
export const defaults:Config={theme:"lavender",opacity:1,accounts:[{id:'codex-local',name:'Codex',provider:'codex'}],interval:300,dock:true,pinned:false,shortcut:'Ctrl+Alt+T',yellow:30,red:10,moneyYellow:20,moneyRed:5};
export function severity(m:Metric,c:Config):'good'|'warn'|'danger'|'neutral'{
 if(m.label.includes('累计用量'))return 'neutral';
 const value=m.total&&m.total>0?m.remaining/m.total*100:m.remaining;
 const money=['CNY','USD'].includes(m.unit)&&!m.total;
 return value<=(money?c.moneyRed:c.red)?'danger':value<=(money?c.moneyYellow:c.yellow)?'warn':'good';
}
export function isStale(s:Snapshot,c:Config){return Date.now()-Date.parse(s.observedAt)>Math.max(c.interval*2,600)*1000}
export function backoff(interval:number,failures:number){return Math.min(3600,interval*2**Math.min(failures,6))*1000}
