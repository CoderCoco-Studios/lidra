import {build} from 'esbuild'; import vm from 'node:vm'; import {createRequire} from 'node:module';
const names=process.argv.slice(2);
const web=['TextEncoder','TextDecoder','URL','URLSearchParams','fetch','Headers','Request','Response','AbortController','AbortSignal','setTimeout','clearTimeout','setInterval','clearInterval','queueMicrotask','structuredClone','crypto','performance','console','atob','btoa','Event','EventTarget','Blob','FormData','ReadableStream','WritableStream','TransformStream','CompressionStream','DecompressionStream','MessageChannel','WebSocket','BroadcastChannel','CustomEvent','DOMException'];
for(const n of names){ let t=performance.now(),r;
 try{ r=await build({stdin:{contents:`export * from ${JSON.stringify(n)}; import * as all from ${JSON.stringify(n)}; export default all.default;`,resolveDir:'.'},bundle:true,platform:'browser',format:'iife',globalName:'lib',write:false,logLevel:'silent',minify:true,target:'es2022'}) }
 catch(e){ const bad=[...new Set(e.errors.map(x=>x.text.replace(/^Could not resolve /,'')+' in '+(x.location?.file??'')))]; console.log(n,'NO build:',bad.length,bad.slice(0,2).join('; ').slice(0,170)); continue }
 const code=r.outputFiles[0].text, ms=performance.now()-t|0;
 const g={}; for(const k of web) if(globalThis[k]!==undefined) g[k]=globalThis[k]; g.self=g; g.globalThis=g;
 const c=vm.createContext(g);
 try{ vm.runInContext(code,c); console.log(n,'yes',(code.length/1024|0)+'KB',ms+'ms', Object.keys(vm.runInContext('lib',c)).length+' names', r.warnings.length?('warn '+r.warnings[0].text.slice(0,80)):'') }catch(e){console.log(n,'NO load:',e.message.slice(0,120))}
}
