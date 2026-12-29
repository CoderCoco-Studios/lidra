#include <pthread.h>
#include <stdio.h>
void add(int); int sum(void);
static void*w(void*x){add(1000);return 0;}
int main(){pthread_t a,b;pthread_create(&a,0,w,0);pthread_create(&b,0,w,0);pthread_join(a,0);pthread_join(b,0);printf("sum %d\n",sum());}
