#include <pthread.h>
#include <stdio.h>
#include "g/libg.h"
static void*w(void*x){Bump(1000);return 0;}
int main(int c,char**v){ if(c>1){Add(1000);return 0;} pthread_t a,b;pthread_create(&a,0,w,0);pthread_create(&b,0,w,0);pthread_join(a,0);pthread_join(b,0);puts("done");}
