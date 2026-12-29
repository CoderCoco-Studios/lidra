#include "prices.h"
#include <stdio.h>
#include <string.h>
#include <time.h>
#include <pthread.h>
static double now(){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec*1e6+t.tv_nsec/1e3;}
static uint8_t b[1000];static int64_t n;
static void i(int64_t v){memcpy(b+n,&v,8);n+=8;} static void s(const char*t){i(strlen(t));memcpy(b+n,t,strlen(t));n+=strlen(t);}
static void order(const char*code){n=0;i(1);i(3);for(int k=0;k<3;k++){s("Tea 👍🏽");s("2.50");i(3);}i(1);s(code);}
static int yes(void*w,const uint8_t*a,int64_t z){return (*(int*)w)++%2;} static int no(void*w,const uint8_t*a,int64_t z){return -1;}
static void go(int what,const char*name,int times,int(*ask)(void*,const uint8_t*,int64_t)){uint8_t*o=0;int64_t z=0;int w=0,st;double t=now();for(int k=0;k<times;k++){o=0;st=prices_call(what,b,n,&o,&z,ask,&w);if(k<times-1&&o)prices_free(o);}t=now()-t;printf("%-34s %8.3f us  status %d %.*s\n",name,t/times,st,what%16==3||what%16==1||what%16==2?0:(int)z,o?(char*)o:"");prices_free(o);}
static void*other(void*p){int64_t r;for(int k=0;k<200000;k++){uint8_t*o;int64_t z;uint8_t in[8]={5};prices_call(2|16,in,8,&o,&z,0,0);memcpy(&r,o,8);prices_free(o);if(r!=5)printf("WRONG %ld\n",r);if(k>20000)break;}return 0;}
int main(){int64_t r;double t=now();for(int k=0;k<1000000;k++)prices_twice(k,&r);printf("twice direct %.4f us\n",(now()-t)/1e6);
printf("too big: %d\n",prices_twice(1LL<<62,&r));
order("TEN");go(0,"total",100000,0);order("TWO");go(0,"total, error",100000,0);
n=0;i(1LL<<62);go(1,"bug",10000,0);
n=0;i(9);go(2,"deep 9, here",100000,0);go(2|16,"deep 9, thread of its own",20000,0);go(2|32,"deep 9, stack of its own",100000,0);
n=0;i(9999);go(2|16,"deep 9999 thread",200,0);go(2|32,"deep 9999 stack",200,0);n=0;i(10001);go(2|16,"deep 10001",20,0);
n=0;i(3);for(int k=0;k<3;k++){s("Tea");s("2.50");i(3);}go(3,"3 asks, here",100000,yes);go(3|16,"3 asks from thread",5000,yes);go(3,"ask throws",10000,no);go(3|16,"throws, thread",5000,no);
pthread_t p[4];for(int k=0;k<4;k++)pthread_create(p+k,0,other,0);for(int k=0;k<4;k++)pthread_join(p[k],0);puts("4 threads ok");}
