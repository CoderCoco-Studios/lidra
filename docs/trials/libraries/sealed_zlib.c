#include <stdlib.h>
#include <string.h>
#include "zlib.h"
__attribute__((export_name("room"))) void*room(unsigned long n){return malloc(n);}
__attribute__((export_name("drop"))) void drop(void*p){free(p);}
__attribute__((export_name("press"))) int press(void*o,unsigned long*l,const void*s,unsigned long n){return compress(o,l,s,n);}
__attribute__((export_name("bad"))) int bad(int n){volatile char*p=(char*)(unsigned long)n;return p[0]=1;}
__attribute__((export_name("forever"))) int forever(int n){return n<=0?0:1+forever(n-1)*(int)strlen("a");}
