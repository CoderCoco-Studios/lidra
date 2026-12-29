/* Three libraries compiled to WebAssembly, turned back into C and linked into one native program. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include "wasm-rt.h"
#include "wasm-rt-impl.h"
#include "z.h"
#include "rs.h"
#include "q.h"
#ifdef PLAIN
#include <zlib.h>
#endif
struct w2c_wasi__snapshot__preview1{wasm_rt_memory_t*m;};typedef struct w2c_wasi__snapshot__preview1 S;
#define F(n) w2c_wasi__snapshot__preview1_##n
#define AT(p) (s->m->data+(p))
u32 F(environ_get)(S*s,u32 a,u32 b){return 0;}
u32 F(environ_sizes_get)(S*s,u32 a,u32 b){memset(AT(a),0,4);memset(AT(b),0,4);return 0;}
u32 F(random_get)(S*s,u32 p,u32 n){memset(AT(p),7,n);return 0;}
void F(proc_exit)(S*s,u32 c){wasm_rt_trap(WASM_RT_TRAP_UNREACHABLE);}
u32 F(clock_time_get)(S*s,u32 i,u64 p,u32 o){struct timespec t;clock_gettime(CLOCK_REALTIME,&t);u64 v=t.tv_sec*1000000000ull+t.tv_nsec;memcpy(AT(o),&v,8);return 0;}
u32 F(fd_write)(S*s,u32 fd,u32 v,u32 n,u32 out){u32 all=0;for(u32 i=0;i<n;i++){u32 p,l;memcpy(&p,AT(v+8*i),4);memcpy(&l,AT(v+8*i+4),4);fwrite(AT(p),1,l,stderr);all+=l;}memcpy(AT(out),&all,4);return 0;}
u32 F(fd_close)(S*s,u32 a){return 8;}u32 F(fd_fdstat_get)(S*s,u32 a,u32 b){return 8;}u32 F(fd_seek)(S*s,u32 a,u64 b,u32 c,u32 d){return 8;}
static double now(){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec*1e6+t.tv_nsec/1e3;}
#define SAFE(what,x) do{wasm_rt_trap_t t=wasm_rt_impl_try();if(t)printf("%s: caught \"%s\", still running\n",what,wasm_rt_strerror(t));else{x;}}while(0)
int main(int c,char**v){
 double t=now();wasm_rt_init();S rw,qw;w2c_z z;w2c_rs r;w2c_q q;
 wasm2c_z_instantiate(&z);w2c_z_0x5Finitialize(&z);printf("zlib ready %.0f us\n",now()-t);t=now();
 wasm2c_rs_instantiate(&r,&rw);rw.m=w2c_rs_memory(&r);printf("rust ready %.0f us\n",now()-t);
 /* zlib */
 u32 n=10000000,room=n+n/1000+100;u8*data=malloc(n);for(u32 i=0;i<n;i++)data[i]="lidra calls libraries "[(i*i>>5)%22];
 u32 in=w2c_z_room(&z,n),out=w2c_z_room(&z,room),len=w2c_z_room(&z,4);u8*m=w2c_z_memory(&z)->data;t=now();memcpy(m+in,data,n);double copy=now()-t;memcpy(m+len,&room,4);t=now();int e=w2c_z_press(&z,out,len,in,n);u32 used;memcpy(&used,m+len,4);printf("zlib 10 MB: %d, %u bytes, %.0f ms, copy in %.1f ms\n",e,used,(now()-t)/1e3,copy/1e3);
#ifdef PLAIN
 uLongf l=room;u8*o=malloc(room);t=now();compress(o,&l,data,n);printf("zlib 10 MB native: %lu bytes, %.0f ms\n",l,(now()-t)/1e3);
#endif
 SAFE("write outside its memory",w2c_z_bad(&z,-5));SAFE("endless recursion",w2c_z_forever(&z,2000000000));
 /* rust */
 const char*txt="Hello Wörld, it's me";u32 k=strlen(txt),p=w2c_rs_room(&r,k);memcpy(rw.m->data+p,txt,k);u64 g=w2c_rs_slug_of(&r,p,k);printf("rust slug: %.*s\n",(int)(u32)g,rw.m->data+(g>>32));
 t=now();for(int i=0;i<100000;i++){memcpy(rw.m->data+p,txt,k);g=w2c_rs_slug_of(&r,p,k);w2c_rs_drop_it(&r,g>>32,(u32)g);}printf("rust slug, whole call: %.2f us\n",(now()-t)/1e5);
 SAFE("rust panic",w2c_rs_panics(&r,1));
 /* javascript */
 FILE*f=fopen("bundle.js","rb");static char js[2000000];u32 jn=fread(js,1,sizeof js-1,f);
 t=now();wasm2c_q_instantiate(&q,&qw);qw.m=w2c_q_memory(&q);w2c_q_0x5Finitialize(&q);p=w2c_q_room(&q,jn+1);memcpy(qw.m->data+p,js,jn+1);e=w2c_q_load(&q,p,jn);printf("javascript engine and three libraries read: %.1f ms, %d\n",(now()-t)/1e3,e);
#define ASK(s) ({const char*_s=s;u32 _k=strlen(_s);u32 _p=w2c_q_room(&q,_k+1);memcpy(qw.m->data+_p,_s,_k+1);u32 _r=w2c_q_run(&q,_p,_k);w2c_q_drop(&q,_p);_r;})
 const char*A[]={"{\"lib\":\"slugify\",\"args\":[\"Hello World\",{\"lower\":true}]}","{\"lib\":\"lodash\",\"name\":\"chunk\",\"args\":[[1,2,3,4,5],2]}","{\"lib\":\"slugify\",\"args\":[5]}"};
 for(int i=0;i<3;i++){t=now();u32 a=ASK(A[i]);printf("js: %s  first %.2f ms\n",(char*)qw.m->data+a,(now()-t)/1e3);}
 t=now();for(int i=0;i<20000;i++)w2c_q_drop(&q,ASK(A[0]));printf("js slugify, whole call: %.1f us\n",(now()-t)/2e4);
 return 0;}
