import fs from "fs"; import {createRequire} from "module"; import assert from "assert";
const enc=new TextEncoder,dec=new TextDecoder;
class NoSuchCode extends Error{} class LidraBug extends Error{}
const i=n=>{const b=Buffer.alloc(8);b.writeBigInt64LE(BigInt(n));return b}, s=t=>{const b=Buffer.from(t);return Buffer.concat([i(b.length),b])};
const lines=l=>Buffer.concat([i(l.length),...l.flatMap(([a,b,n])=>[s(a),s(b),i(n)])]);
const tea=Array(3).fill(["Tea 👍🏽","2.50",3]);
const mod=new WebAssembly.Module(fs.readFileSync("prices.wasm")); console.log(WebAssembly.Module.imports(mod).map(x=>x.name).join(" "));
let asking,held,x; const none=()=>52;
const inst=new WebAssembly.Instance(mod,{lidra:{ask:(at,n)=>asking(Buffer.from(x.memory.buffer.slice(at,at+n)))},wasi_snapshot_preview1:new Proxy({},{get:()=>none})}); x=inst.exports; x._initialize();
function wasm(what,data,f){ asking=f; const p=x.malloc(data.length+16); new Uint8Array(x.memory.buffer,p,data.length).set(data); const o=p+data.length+7&~7; const q=x.malloc(16); const st=x.prices_call(what,p,BigInt(data.length),q,q+8,0,0); const v=new DataView(x.memory.buffer); if(st==3){x.prices_free(p);x.prices_free(q);return [3]} const at=v.getUint32(q,true),n=Number(v.getBigInt64(q+8,true)); const r=Buffer.from(x.memory.buffer.slice(at,at+n)); x.prices_free(at);x.prices_free(p);x.prices_free(q); return [st,r]; }
const addon=createRequire(import.meta.url)("./prices.node"); 
for(const [name,raw,deep] of [["wasm",wasm,0],["addon",(w,d,f)=>addon(w,d,f)??[3],16]]){
 const call=(w,d,f)=>{let err;const g=f&&(b=>{try{return f(b)?1:0}catch(e){err=e;return -1}});let r; r=raw(w,d,name=="addon"?f:g); if(r[0]==3)throw err; if(r[0]==2)throw new LidraBug(r[1].toString()); if(r[0]==1){const n=Number(r[1].readBigInt64LE(0));throw new NoSuchCode(r[1].subarray(8,8+n).toString())} return r[1]};
 const total=c=>call(0,Buffer.concat([i(1),lines(tea),i(1),s(c)])).toString();
 console.log(name,total("TEN")); const own=new RangeError("mine");
 for(const f of [()=>total("👍🏽"),()=>call(1,i(2n**62n)),()=>call(3,lines(tea),()=>{throw own}),()=>call(3|deep,lines(tea),()=>{throw own}),()=>call(2|deep,i(9999)),()=>call(2|deep,i(10001)),()=>call(2,i(9000))]) try{console.log("gave",f().length)}catch(e){console.log(e.constructor.name,e.message,e===own)}
 console.log(call(3|deep,lines(tea),b=>true).length);
 let t=performance.now();for(let k=0;k<20000;k++)total("TEN");console.log(name,"total us",(performance.now()-t)/20);
 }
