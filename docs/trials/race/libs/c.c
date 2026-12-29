#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
static int total;
void add(int n){ for(int i=0;i<n;i++) total++; }
int sum(void){ return total; }
