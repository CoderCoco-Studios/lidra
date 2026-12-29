/* How several tasks can change one large table, timed. Used by the together design.
   clang -O2 -std=c11 -pthread shared.c -o shared
   ./shared 8000000 8000000 1     large table, tight loop
   ./shared 100 8000000 1         small table, tight loop
   ./shared 8000000 1000000 400   large table, more work between changes */
#include <pthread.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
static double now(){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec+t.tv_nsec/1e9;}
static size_t N;static int T;static long OPS;static int mode,WORK;
static int64_t*tab;static int64_t**priv;static pthread_mutex_t big=PTHREAD_MUTEX_INITIALIZER;
#define S 4096
typedef struct{_Alignas(64) pthread_mutex_t m;}L;static L st[S];
static inline uint64_t rnd(uint64_t*x){*x+=0x9E3779B97F4A7C15ull;uint64_t z=*x;z=(z^(z>>30))*0xBF58476D1CE4E5B9ull;z=(z^(z>>27))*0x94D049BB133111EBull;return z^(z>>31);}
static void*w(void*a){int id=(int)(intptr_t)a;uint64_t x=id*7919+1;long n=OPS/T;
 if(mode==4){priv[id]=malloc(N*8);memcpy(priv[id],tab,N*8);}
 for(long i=0;i<n;i++){uint64_t q=0;for(int z=0;z<WORK;z++)q^=rnd(&x);size_t k=q%N;
  switch(mode){case 0:tab[k]++;break;
  case 1:pthread_mutex_lock(&big);tab[k]++;pthread_mutex_unlock(&big);break;
  case 2:{L*l=&st[k%S];pthread_mutex_lock(&l->m);tab[k]++;pthread_mutex_unlock(&l->m);break;}
  case 3:atomic_fetch_add_explicit((_Atomic int64_t*)&tab[k],1,memory_order_relaxed);break;
  case 4:priv[id][k]++;break;}}
 return 0;}
/* mode 5: owner by range; each thread walks all updates, applies its own */
static void*own(void*a){int id=(int)(intptr_t)a;size_t lo=N/T*id,hi=id==T-1?N:N/T*(id+1);
 for(int t=0;t<T;t++){uint64_t x=t*7919+1;for(long i=0;i<OPS/T;i++){size_t k=rnd(&x)%N;if(k>=lo&&k<hi)tab[k]++;}}return 0;}
int main(int c,char**v){N=atol(v[1]);OPS=atol(v[2]);WORK=atoi(v[3]);char*nm[]={"one job in place","one lock","4096 locks","atomic","copy each, then add up","each job owns a part"};
 for(int i=0;i<S;i++)pthread_mutex_init(&st[i].m,0);
 for(mode=0;mode<(WORK==1?6:5);mode++)for(int tt=(mode?2:1);tt<=(mode?4:1);tt*=2){T=tt;double best=1e9;int ok=1;for(int r=0;r<3;r++){tab=malloc(N*8);memset(tab,0,N*8);priv=calloc(T,sizeof*priv);
  double t=now();pthread_t p[8];for(int i=0;i<T;i++)pthread_create(&p[i],0,mode==5?own:w,(void*)(intptr_t)i);for(int i=0;i<T;i++)pthread_join(p[i],0);
  if(mode==4)for(int i=0;i<T;i++)for(size_t k=0;k<N;k++)tab[k]+=priv[i][k];
  t=now()-t;if(t<best)best=t;int64_t s=0;for(size_t k=0;k<N;k++)s+=tab[k];if(s!=OPS/T*T)ok=0;for(int i=0;i<T;i++)free(priv[i]);free(priv);free(tab);}
  printf("%-24s jobs=%d %7.1f ms %5.1f ns/op %s\n",nm[mode],T,best*1e3,best*1e9/OPS,ok?"right":"WRONG");}
}
