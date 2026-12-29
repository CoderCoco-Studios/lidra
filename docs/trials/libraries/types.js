// How much of a library's own TypeScript declarations maps to Lidra types without asking anyone?
const ts=require('typescript'),path=require('path');
const libs=process.argv.slice(2);
for(const lib of libs){
 const file=path.resolve('probe_'+lib.replace(/\W/g,'_')+'.ts');
 const host=ts.createCompilerHost({});const old=host.getSourceFile;host.getSourceFile=(f,...a)=>f===file?ts.createSourceFile(f,`import * as lib from ${JSON.stringify(lib)}; export {lib};`,99,true):old(f,...a);
 const old2=host.fileExists;host.fileExists=f=>f===file||old2(f);
 const t0=Date.now();
 const prog=ts.createProgram([file],{module:100,moduleResolution:100,target:99,strict:true,esModuleInterop:true,types:['node'],skipLibCheck:true},host);
 const c=prog.getTypeChecker();const sf=prog.getSourceFile(file);const sym=c.getSymbolAtLocation(sf.statements[0].moduleSpecifier);
 if(!sym){console.log(lib,'no types');continue}
 const F=ts.TypeFlags;let why={};const no=w=>{why[w]=(why[w]||0)+1;return null};
 function map(t,d=0,seen=[]){ if(d>6)return 'deep';
  if(t.flags&(F.Any|F.Unknown))return no('any');if(t.flags&F.Never)return no('never');if(t.flags&F.TypeParameter)return no('type parameter');
  if(t.flags&F.StringLike)return 'Text';if(t.flags&F.NumberLike)return 'Float';if(t.flags&F.BooleanLike)return 'Bool';if(t.flags&F.BigIntLike)return 'Int';
  if(t.flags&(F.Void|F.Undefined|F.Null))return 'nothing';if(t.flags&F.ESSymbolLike)return no('symbol');
  if(t.isUnion()){const p=t.types.filter(x=>!(x.flags&(F.Undefined|F.Null|F.Void)));const m=[...new Set(p.map(x=>map(x,d+1,seen)))];if(m.includes(null))return null;if(m.length==1)return p.length<t.types.length?`Option<${m[0]}>`:m[0];return no('one of several')}
  if(t.isIntersection())return no('mixed');
  const n=t.symbol&&t.symbol.name;
  if(c.isArrayType(t)){const e=map(c.getTypeArguments(t)[0],d+1,seen);return e&&`List<${e}>`}
  if(n=='Promise'){const e=map(c.getTypeArguments(t)[0],d+1,seen);return e}
  if(['Uint8Array','Buffer'].includes(n))return 'Bytes';if(n=='Date')return 'Moment';
  if(t.getCallSignatures().length)return 'fn';
  if(seen.includes(t))return n;
  if(t.symbol&&(t.symbol.flags&ts.SymbolFlags.Class))return n+' (held)';
  const ps=c.getPropertiesOfType(t);if(ps.some(p=>c.getTypeOfSymbol(p).getCallSignatures().length))return n+' (held)';
  return 'record'+(ps.length?'':'!')}
 const eq=sym.exports.get('export=');
 let ok=0,all=0,first={};const ex=[];
 const use=(name,sig)=>{all++;why={};let good=true,ps=[];
  for(const p of sig.parameters){const m=map(c.getTypeOfSymbolAtLocation(p,sf));ps.push(p.name+': '+m);if(!m)good=false}
  const r=map(sig.getReturnType());if(!r)good=false;if(good)ok++;else for(const k in why)first[k]=(first[k]||0)+1;
  if(ex.length<3)ex.push(`${name}(${ps.join(', ')}) -> ${r}`)};
 const list=c.getExportsOfModule(sym);if(eq&&!list.some(e=>e.name=="default"))list.push(Object.assign(Object.create(eq.flags&ts.SymbolFlags.Alias?c.getAliasedSymbol(eq):eq),{}));
 for(const e of list){const t=c.getTypeOfSymbolAtLocation(e,sf);const s=t.getCallSignatures();if(s.length){let best=null;use(e.name,s[0])}
  else if(t.getConstructSignatures().length){const i=t.getConstructSignatures()[0];use('new '+e.name,i);for(const p of c.getPropertiesOfType(i.getReturnType())){const q=c.getTypeOfSymbolAtLocation(p,sf).getCallSignatures();if(q.length)use(e.name+'.'+p.name,q[0])}}
  if(e.name=='default'||(eq&&e===list.at(-1)))for(const p of c.getPropertiesOfType(t)){const q=c.getTypeOfSymbolAtLocation(p,sf).getCallSignatures();if(q.length&&!(p.name in Function.prototype))use('default.'+p.name,q[0])}}
 console.log(lib.padEnd(18),`${ok}/${all}`.padEnd(9),Date.now()-t0+'ms',JSON.stringify(first));for(const x of ex)console.log('    '+x.slice(0,150))}
