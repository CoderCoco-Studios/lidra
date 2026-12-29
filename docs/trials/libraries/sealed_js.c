#include <stdlib.h>
#include <string.h>
#include "quickjs.h"
#define X(n) __attribute__((export_name(#n))) n
static JSContext*c;static JSValue call;
void*X(room)(unsigned long n){return malloc(n);}
void X(drop)(void*p){free(p);}
/* Loads JavaScript that leaves a function call(text) -> text in globalThis.call. */
int X(load)(const char*s,unsigned long n){if(!c)c=JS_NewContext(JS_NewRuntime());JSValue v=JS_Eval(c,s,n,"lib.js",0);int bad=JS_IsException(v);JS_FreeValue(c,v);JSValue g=JS_GetGlobalObject(c);call=JS_GetPropertyStr(c,g,"call");JS_FreeValue(c,g);return bad;}
char*X(run)(const char*s,unsigned long n){JSValue a=JS_NewStringLen(c,s,n);JSValue r=JS_Call(c,call,JS_UNDEFINED,1,&a);JS_FreeValue(c,a);const char*t=JS_ToCString(c,JS_IsException(r)?JS_GetException(c):r);JS_FreeValue(c,r);char*o=strdup(t?t:"null");JS_FreeCString(c,t);return o;}
