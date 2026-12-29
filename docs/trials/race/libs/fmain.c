#include <pthread.h>
#include <stdio.h>
void put(void); int get(void);
static void*w(void*x){put();return 0;}
int main(){pthread_t a;pthread_create(&a,0,w,0);printf("%d\n",get());pthread_join(a,0);}
