// For JavaScript libraries that ship no types: what can be worked out from the code alone,
// and how often is that right? The community's types (@types) are the answers.
const ts=require('typescript'),path=require('path'),fs=require('fs');const F=ts.TypeFlags;
const base={module:100,moduleResolution:100,target:99,strict:true,esModuleInterop:true,types:['node'],typeRoots:[path.resolve('node_modules/@types')],skipLibCheck:true};
function kind(c,t,d=0){if(d>4)return '?';
 if(t.flags&(F.Any|F.Unknown|F.TypeParameter))return '?';if(t.flags&F.StringLike)return 'Text';if(t.flags&F.NumberLike)return 'Float';if(t.flags&F.BooleanLike)return 'Bool';
 if(t.flags&F.Never)return '?';if(t.flags&(F.Void|F.Undefined|F.Null))return 'nothing';
 if(t.isUnion()){const p=t.types.filter(x=>!(x.flags&(F.Undefined|F.Null|F.Void)));const m=[...new Set(p.map(x=>kind(c,x,d+1)))];return m.length==1?m[0]:m.includes('?')?'?':m.sort().join('|')}
 if(c.isArrayType(t)||c.isTupleType(t)){const e=c.getTypeArguments(t)[0];return 'List<'+(e?kind(c,e,d+1):'?')+'>'}
 if(t.getCallSignatures().length)return 'fn';
 const n=t.symbol&&t.symbol.name;if(['Date','Promise','RegExp','Error'].includes(n))return n;
 return c.getPropertiesOfType(t).length||c.getStringIndexType?.(t)?'record':'?'}
function shapes(prog,file,spec){const c=prog.getTypeChecker(),sf=prog.getSourceFile(file),sym=c.getSymbolAtLocation(sf.statements[0].moduleSpecifier);const out={};if(!sym)return out;
 const add=(n,t)=>{const s=t.getCallSignatures()[0];if(s&&!out[n])out[n]={in:s.parameters.map(p=>kind(c,c.getTypeOfSymbolAtLocation(p,sf))),names:s.parameters.map(p=>p.name),out:kind(c,s.getReturnType())}};
 const whole=(t)=>{add('(itself)',t);for(const p of c.getPropertiesOfType(t))if(!(p.name in Function.prototype)&&p.name!='default')add(p.name,c.getTypeOfSymbolAtLocation(p,sf))};
 const eq=sym.exports?.get('export=');if(eq)whole(c.getTypeOfSymbolAtLocation(eq.flags&ts.SymbolFlags.Alias?c.getAliasedSymbol(eq):eq,sf));
 for(const e of c.getExportsOfModule(sym)){const t=c.getTypeOfSymbolAtLocation(e,sf);if(e.name=='default')whole(t);else add(e.name,t)}return out}
function program(dir,lib,js,over={}){const file=path.resolve(dir,'probe.ts'),opt={...base,...(js?{allowJs:true,checkJs:true,maxNodeModuleJsDepth:3}:{})};
 const h=ts.createCompilerHost(opt),g=h.getSourceFile,e=h.fileExists,r=h.readFile;const text=f=>f===file?`import * as lib from ${JSON.stringify(lib)}; export {lib};`:over[f];
 h.getSourceFile=(f,o)=>text(f)!==undefined?ts.createSourceFile(f,text(f),o,true):g(f,o);h.fileExists=f=>text(f)!==undefined||e(f);h.readFile=f=>text(f)??r(f);
 return [ts.createProgram([file],opt,h),file,opt]}
// TypeScript's own "infer from usage" repair, applied to every file of the library.
function infer(dir,lib){const [p,,opt]=program(dir,lib,true);const files=p.getSourceFiles().map(s=>s.fileName).filter(f=>/\.[cm]?js$/.test(f)&&f.includes(`/node_modules/${lib}/`));
 // Its repairs skip node_modules, so the files are given under another name.
 const real=f=>f.replace('/LIB/','/node_modules/'),alias=f=>f.replace('/node_modules/','/LIB/');const fs2=files.map(alias);const over={};
 const o={...opt,noImplicitAny:true};const host={getScriptFileNames:()=>fs2,getScriptVersion:()=>'1',getScriptSnapshot:f=>{const s=ts.sys.readFile(real(f));return s===undefined?undefined:ts.ScriptSnapshot.fromString(s)},getCurrentDirectory:()=>path.resolve(dir),getCompilationSettings:()=>o,getDefaultLibFileName:x=>ts.getDefaultLibFilePath(x),fileExists:f=>ts.sys.fileExists(real(f)),readFile:f=>ts.sys.readFile(real(f)),directoryExists:f=>ts.sys.directoryExists(real(f))};
 const ls=ts.createLanguageService(host);for(const f of fs2){let ch=[];try{ch=ls.getCombinedCodeFix({type:'file',fileName:f},'inferFromUsage',{},{}).changes}catch(e){}
  for(const c of ch){let s=ts.sys.readFile(real(c.fileName));for(const t of [...c.textChanges].sort((a,b)=>b.span.start-a.span.start))s=s.slice(0,t.span.start)+t.newText+s.slice(t.span.start+t.span.length);over[real(c.fileName)]=s}}
 return over}
const tot={};let show=process.env.SHOW;
for(const lib of process.argv.slice(2)){const t0=Date.now();const [tp,tf]=program('typ',lib,false);const truth=shapes(tp,tf);
 const row=[];for(const way of ['plain','inferred']){const [p,f]=program('.',lib,true,way=='plain'?{}:infer('.',lib));const got=shapes(p,f);
  const s={right:0,wrong:0,open:0,missing:0,loose:0};const cmp=(g,w,n)=>{if(w==='?'||w===undefined)return;if(g===undefined){s.missing++;return}const a=new Set(g.split('|')),b=w.split('|');if(g==='?'||g==='List<?>')s.open++;else if(g===w)s.right++;else if([...a].every(x=>b.includes(x)))s.loose++;else{s.wrong++;if(show&&way=='inferred')console.log('   ',lib,n,'guessed',g,'is',w)}};
  for(const n in truth){const g=got[n];truth[n].in.forEach((w,i)=>cmp(g&&(g.in[i]??'?'),w,n+'#'+i));cmp(g&&g.out,truth[n].out,n+' ->')}
  for(const k in s){tot[way]??={};tot[way][k]=(tot[way][k]||0)+s[k]}row.push(way+' '+JSON.stringify(s))}
 console.log(lib.padEnd(20),Object.keys(truth).length,'fns',row.join('  '),Date.now()-t0+'ms')}
console.log(tot);
