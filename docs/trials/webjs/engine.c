#include "quickjs.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
int main(int c,char**v){ JSRuntime*r=JS_NewRuntime(); JS_SetMaxStackSize(r,1<<20); JSContext*x=JS_NewContext(r);
 static char b[1<<21]; int n=fread(b,1,sizeof b-1,stdin); JSValue a=JS_Eval(x,b,n,"in",0); if(JS_IsException(a))a=JS_GetException(x);const char*z=JS_ToCString(x,a); const char*z2=JS_ToCString(x,a); printf("%d %s\n",n,z2?z2:"null");fflush(stdout); }
