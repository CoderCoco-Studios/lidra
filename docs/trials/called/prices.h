#include <stdint.h>
int prices_call(int what,const uint8_t*in,int64_t size,uint8_t**out,int64_t*out_size,int(*ask)(void*,const uint8_t*,int64_t),void*with);
void prices_free(void*);
int prices_twice(int64_t n,int64_t*out);
