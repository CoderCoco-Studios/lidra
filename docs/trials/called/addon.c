#include <node_api.h>
#include <stdlib.h>
#include <stdbool.h>
#include "prices.h"
typedef struct {napi_env e; napi_value f;} asker;
static int ask(void*w,const uint8_t*a,int64_t z){asker*q=w;napi_value b,r,u;void*p;napi_create_buffer_copy(q->e,z,a,&p,&b);napi_get_undefined(q->e,&u);if(napi_call_function(q->e,u,q->f,1,&b,&r)!=napi_ok)return -1;bool v;napi_get_value_bool(q->e,r,&v);return v;}
static napi_value call(napi_env e,napi_callback_info in){size_t n=3;napi_value a[3];napi_get_cb_info(e,in,&n,a,0,0);int w;napi_get_value_int32(e,a[0],&w);void*p;size_t z;napi_get_buffer_info(e,a[1],&p,&z);asker q={e,a[2]};uint8_t*o=0;int64_t oz=0;int st=prices_call(w,p,z,&o,&oz,ask,&q);if(st==3)return 0;napi_value r,s,b;void*bp;napi_create_array(e,&r);napi_create_int32(e,st,&s);napi_create_buffer_copy(e,oz,o,&bp,&b);prices_free(o);napi_set_element(e,r,0,s);napi_set_element(e,r,1,b);return r;}
NAPI_MODULE_INIT(){napi_value f;napi_create_function(env,"call",4,call,0,&f);return f;}
