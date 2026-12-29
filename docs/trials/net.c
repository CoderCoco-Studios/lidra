#include <dlfcn.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
typedef void C; 
static double now(){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec*1e3+t.tv_nsec/1e6;}
static size_t got; static size_t take(char*p,size_t a,size_t b,void*u){got+=a*b;return a*b;}
int main(int n,char**v){double a=now();void*l=dlopen("libcurl.so.4",RTLD_NOW);if(!l){puts(dlerror());return 1;}
C*(*init)()=dlsym(l,"curl_easy_init");int(*set)(C*,int,...)=dlsym(l,"curl_easy_setopt");int(*go)(C*)=dlsym(l,"curl_easy_perform");int(*info)(C*,int,...)=dlsym(l,"curl_easy_getinfo");const char*(*why)(int)=dlsym(l,"curl_easy_strerror");
C*c=init();printf("loaded in %.1f ms\n",now()-a);
for(int i=1;i<n;i++){long code=0;got=0;set(c,10002,v[i]);set(c,20011,take);a=now();int r=go(c);info(c,0x200000+2,&code);printf("%s: %d %s, status %ld, %zu bytes, %.0f ms\n",v[i],r,why(r),code,got,now()-a);}}
