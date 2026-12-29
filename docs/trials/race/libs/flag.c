#include <stdatomic.h>
static int data; static atomic_int ready;
void put(void){ data=42; atomic_store_explicit(&ready,1,memory_order_release);} 
int get(void){ while(!atomic_load_explicit(&ready,memory_order_acquire)); return data; }
