/* Each call's memory on a list, so that all of it can be given back. */
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
typedef struct link { struct link *next, **at; } link_t2;
static _Thread_local link_t2 *mine;
static void *own_realloc(void *p, size_t n){ link_t2*l=p?(link_t2*)p-1:0; if(l){*l->at=l->next; if(l->next)l->next->at=l->at;} l=realloc(l,n+sizeof*l); if(!l)return 0; l->next=mine; l->at=&mine; if(mine)mine->at=&l->next; mine=l; return l+1; }
static void own_free(void*p){ if(!p)return; link_t2*l=(link_t2*)p-1; *l->at=l->next; if(l->next)l->next->at=l->at; free(l); }
static void own_end(link_t2*was){ (void)was; while(mine){link_t2*l=mine; mine=l->next; free(l);} }
