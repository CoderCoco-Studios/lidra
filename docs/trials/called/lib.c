#ifdef __wasm__
#define TASKLESS
#endif
#include "own.h"
#define realloc own_realloc
#define free own_free
#define malloc(n) own_realloc(0,n)
#include "prices.c"
#undef malloc
#undef realloc
#undef free
#include "prices.h"
#define SHOW __attribute__((visibility("default")))
/* A call: marks where a bug goes, and turns how it ended into a status. */
typedef struct { const uint8_t *at, *end; bool bad; } in_t;
static int64_t get_int(in_t *in){ int64_t n=0; if(in->end-in->at<8){in->bad=1;return 0;} memcpy(&n,in->at,8); in->at+=8; return n; }
static text *get_text(in_t *in){ int64_t n=get_int(in); if(n<0||n>in->end-in->at){in->bad=1;n=0;} text*t=text_of((char*)in->at,n); in->at+=n; return t; }
static T_Prices_Line get_line(in_t *in){ T_Prices_Line l=make(sizeof *l,end_Prices_Line); l->f0=get_text(in); text*d=get_text(in); if(!read_decimal(d->at,d->size,&l->f1))in->bad=1; drop(d); l->f2=get_int(in); return l; }
static T_List_Prices_Line get_lines(in_t *in){ int64_t n=get_int(in); if(n<0||n>in->end-in->at){in->bad=1;n=0;} T_List_Prices_Line l=list_room_Prices_Line(n); while(n--) l->items[l->count++]=get_line(in); return l; }
static text *put_i(text*o,int64_t n){return text_put(o,(char*)&n,8);}
static text *put_t(text*o,text*t){return text_put(put_i(o,t->size),t->at,t->size);}
static text *put_line(text*o,T_Prices_Line l){ o=put_t(o,l->f0); text*d=text_add_decimal(text_room(40),l->f1); o=put_t(o,d); drop(d); return put_i(o,l->f2);}
static _Thread_local char *said;
typedef struct { closure c; int(*ask)(void*,const uint8_t*,int64_t); void*with; } outer;
static _Thread_local bool thrown;
/* ---- a place with room for deep calls ---- */
#ifndef __wasm__
#include <ucontext.h>
#include <sys/mman.h>
typedef struct deepstack { pthread_t t; pthread_mutex_t m; pthread_cond_t c; int state; void(*run)(void*); void*with; struct deepstack*next;
  int(*ask)(void*,const uint8_t*,int64_t); void*ask_with; const uint8_t*ask_at; int64_t ask_size; int answer; } deepstack;
static _Thread_local deepstack *here;
static deepstack *idle_ones; static pthread_mutex_t idle_m=PTHREAD_MUTEX_INITIALIZER;
static void*deep_main(void*p){ deepstack*d=p; here=d; pthread_mutex_lock(&d->m); for(;;){ while(d->state!=1)pthread_cond_wait(&d->c,&d->m); pthread_mutex_unlock(&d->m); d->run(d->with); pthread_mutex_lock(&d->m); d->state=2; pthread_cond_broadcast(&d->c);} }
static void on_deep(void(*run)(void*),void*with){
  pthread_mutex_lock(&idle_m); deepstack*d=idle_ones; if(d)idle_ones=d->next; pthread_mutex_unlock(&idle_m);
  if(!d){ d=calloc(1,sizeof*d); pthread_mutex_init(&d->m,0); pthread_cond_init(&d->c,0); pthread_attr_t a; pthread_attr_init(&a); pthread_attr_setstacksize(&a,(size_t)512<<20); pthread_attr_setdetachstate(&a,1); pthread_create(&d->t,&a,deep_main,d);}
  pthread_mutex_lock(&d->m); d->run=run; d->with=with; d->state=1; pthread_cond_broadcast(&d->c);
  while(d->state!=2){ if(d->state==3){ pthread_mutex_unlock(&d->m); d->answer=d->ask(d->ask_with,d->ask_at,d->ask_size); pthread_mutex_lock(&d->m); d->state=1; pthread_cond_broadcast(&d->c);} else pthread_cond_wait(&d->c,&d->m);} d->state=0; pthread_mutex_unlock(&d->m);
  pthread_mutex_lock(&idle_m); d->next=idle_ones; idle_ones=d; pthread_mutex_unlock(&idle_m);
}
static int ask_back(outer*o,const uint8_t*at,int64_t n){ deepstack*d=here; if(!d)return o->ask(o->with,at,n);
  pthread_mutex_lock(&d->m); d->ask=o->ask; d->ask_with=o->with; d->ask_at=at; d->ask_size=n; d->state=3; pthread_cond_broadcast(&d->c); while(d->state!=1)pthread_cond_wait(&d->c,&d->m); pthread_mutex_unlock(&d->m); return d->answer; }
/* the same with a stack of its own in the same thread */
static _Thread_local struct { ucontext_t back, there; char*stack; void(*run)(void*); void*with; } side;
static void side_main(void){ side.run(side.with); }
static void on_side(void(*run)(void*),void*with){ size_t z=(size_t)512<<20; if(!side.stack) side.stack=mmap(0,z,PROT_READ|PROT_WRITE,MAP_PRIVATE|MAP_ANONYMOUS|MAP_NORESERVE,-1,0);
  getcontext(&side.there); side.there.uc_stack.ss_sp=side.stack; side.there.uc_stack.ss_size=z; side.there.uc_link=&side.back; side.run=run; side.with=with; makecontext(&side.there,side_main,0); swapcontext(&side.back,&side.there); }
#else
__attribute__((import_module("lidra"),import_name("ask"))) int host_ask(const uint8_t*,int);
static int ask_back(outer*o,const uint8_t*at,int64_t n){ return host_ask(at,n); }
#endif
static T_Bool outer_code(closure*self,T_Prices_Line line){ outer*o=(outer*)self; text*t=put_line(text_room(64),line); drop_Prices_Line(line); int a=ask_back(o,(uint8_t*)t->at,t->size); drop(t);
  if(a<0){ thrown=true; caught=0; acting=true; bugged=true; longjmp(after_bug,1);} return a; }

typedef struct { int what; const uint8_t*in; int64_t size; uint8_t**out; int64_t*out_size; int(*ask)(void*,const uint8_t*,int64_t); void*with; int status; } call_t;
static uint8_t *give(text*t,int64_t*n){ *n=t->size; uint8_t*p=malloc(t->size+1); memcpy(p,t->at,t->size); drop(t); return p; }
static void do_one(void*p);
static void do_call(void*p){ jmp_buf was; memcpy(was,after_bug,sizeof was); bool a=acting,t=thrown; int d=depth; link_t2*m=mine; mine=0; do_one(p); own_end(0); mine=m; if(m)m->at=&mine; memcpy(after_bug,was,sizeof was); acting=a; thrown=t; depth=d; }
static void do_one(void*p){ call_t*c=p; thrown=false; bugged=false; acting=true; depth=0;
  if(setjmp(after_bug)){ acting=false; is_ending=false; ending=0; close_down(0); if(thrown){c->status=3;return;} c->status=2; text*t=text_of(caught,strlen(caught)); own_free(caught); caught=0; *c->out=give(t,c->out_size); return; }
  in_t in={c->in,c->in+c->size}; text*o=text_room(32);
  switch(c->what){
  case 0:{ T_Prices_Order r=make(sizeof*r,end_Prices_Order); r->f0=get_int(&in); r->f1=get_lines(&in); int64_t has=get_int(&in); r->f2=(T_Option_Text){has,has?get_text(&in):0}; if(in.bad)raised(&nowhere,"the call's values are not whole"); T_Decimal d=f_Prices_total(r); if(!failed){ o=text_add_decimal(o,d);} break;}
  case 1: o=put_i(o,f_Prices_twice(get_int(&in))); break;
  case 2: o=put_i(o,f_Prices_deep(get_int(&in))); break;
  case 3:{ T_List_Prices_Line l=get_lines(&in); outer*f=make(sizeof*f,end_plain); f->c.code=(void(*)(void))outer_code; f->c.share=0; f->c.same=0; f->ask=c->ask; f->with=c->with; T_List_Prices_Line k=f_Prices_keep_those(l,&f->c); o=put_i(o,k->count); for(int64_t i=0;i<k->count;i++)o=put_line(o,k->items[i]); drop_List_Prices_Line(k); break;}
  }
  acting=false;
  if(failed){ error*e=failed; failed=0; drop(o); o=put_t(text_room(64),((struct E_Prices_NoSuchCode*)e)->f0); text*w=e->kind->words(e); o=put_t(o,w); drop(w); drop(e); c->status=1; } else c->status=0;
  *c->out=give(o,c->out_size);
}
SHOW int prices_call(int what,const uint8_t*in,int64_t size,uint8_t**out,int64_t*out_size,int(*ask)(void*,const uint8_t*,int64_t),void*with){
  call_t c={what&15,in,size,out,out_size,ask,with};
#ifndef __wasm__
  if(what&16) on_deep(do_call,&c); else if(what&32) on_side(do_call,&c); else
#endif
  do_call(&c); return c.status; }
SHOW void prices_free(void*p){free(p);}
SHOW int prices_twice(int64_t n,int64_t*out){ acting=true; depth=0; if(setjmp(after_bug)){acting=false;return 2;} *out=f_Prices_twice(n); acting=false; return 0; }
