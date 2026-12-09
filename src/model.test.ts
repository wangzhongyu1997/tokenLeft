import {describe,it,expect} from 'vitest';
import {severity,defaults,backoff,isStale} from './model';
describe('额度状态',()=>{
 it('百分比和金额使用独立阈值',()=>{expect(severity({label:'额度',remaining:25,total:100,unit:'%'},defaults)).toBe('warn');expect(severity({label:'余额',remaining:25,unit:'CNY'},defaults)).toBe('good');expect(severity({label:'余额',remaining:0,unit:'CNY'},defaults)).toBe('danger');});
 it('会话累计 tokens 不视为剩余额度',()=>{expect(severity({label:'最近会话累计用量',remaining:100,unit:'tokens'},defaults)).toBe('neutral');});
 it('失败退避有上限',()=>{expect(backoff(300,1)).toBe(600000);expect(backoff(300,30)).toBe(3600000);});
 it('历史快照过期',()=>{expect(isStale({id:'a',source:'local',observedAt:'2020-01-01T00:00:00Z',metrics:[]},defaults)).toBe(true);});
});
