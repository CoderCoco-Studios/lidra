// The Node helper: many calls at once, and a function handed to a library that waits for Lidra's answer.
import fs from 'node:fs';import net from 'node:net';import {createRequire} from 'node:module';
const load=createRequire(process.cwd()+'/');const held=new Map();let next=1,left='',waiting=null;const buf=Buffer.alloc(1<<16);
const say=o=>fs.writeSync(4,JSON.stringify(o)+'\n');
const out=v=>v==null?null:typeof v=='object'&&!Array.isArray(v)&&Object.getPrototypeOf(v)!==Object.prototype?(held.set(next,v),{held:next++}):v;
const later=[];
function lines(s){left+=s;const all=left.split('\n');left=all.pop();return all.map(x=>JSON.parse(x))}
/* While a library's own function waits, the pipe is read here, without returning to Node's loop. */
function ask(fn,args){const id=next++;say({back:fn,id,args});let got;const take=m=>{if(m.answer===id)got=m;else later.push(m)};
 for(const m of later.splice(0))take(m);
 while(!got){let n;try{n=fs.readSync(3,buf)}catch(e){if(e.code=='EAGAIN'){Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,0.02);continue}throw e}if(!n)process.exit();lines(buf.toString('utf8',0,n)).forEach(take)}
 if(later.length)setImmediate(()=>later.splice(0).forEach(work));
 if(got.bad)throw Object.assign(new Error(got.bad),{name:'LidraError'});return got.value}
const inn=v=>v&&v.held?held.get(v.held):v&&v.fn?Object.defineProperty((...a)=>ask(v.fn,a.map(out)),'length',{value:v.count}):v;
async function work(m){try{if(m.drop)return held.delete(m.drop);const f=m.on?held.get(m.on):load(m.lib);const a=m.args.map(inn);
 say({id:m.id,ok:out(await(m.name?f[m.name](...a):m.make?new f(...a):f(...a)))})}catch(e){say({id:m.id,bad:{name:e?.name,code:e?.code,message:String(e?.message??e)}})}}
const pipe=new net.Socket({fd:3,readable:true});pipe.on('data',d=>lines(d.toString()).forEach(work));pipe.on('end',()=>process.exit());
