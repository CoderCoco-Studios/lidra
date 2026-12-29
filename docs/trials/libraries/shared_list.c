#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>
#include <time.h>
static double now(){struct timespec t;clock_gettime(1,&t);return t.tv_sec*1e3+t.tv_nsec/1e6;}
int main(){ size_t n=10000000,b=n*8; int fd=memfd_create("list",0); double t0=now(); if(ftruncate(fd,b))return 1;
 double*a=mmap(0,b,3,MAP_SHARED,fd,0); for(size_t i=0;i<n;i++)a[i]=i+.5; double t1=now();
 double*h=malloc(b); for(size_t i=0;i<n;i++)h[i]=i+.5; double t2=now();
 fprintf(stderr,"fill shared %.1f ms, fill ordinary %.1f ms\n",t1-t0,t2-t1);
 char cmd[200]; snprintf(cmd,200,"%s shared_list.py %d %zu",getenv("PY"),fd,b); fflush(0); int r=system(cmd);
 fprintf(stderr,"first after python wrote its own: %.1f\n",a[0]); return r; }
