#include <stdio.h>
#include <setjmp.h>
#include "lib_w.h"
#include "wasm-rt-impl.h"
jmp_buf out;
void wasm_rt_trap(wasm_rt_trap_t why) { longjmp(out, why + 1); }
int main(void) { wasm_rt_init(); static w2c_lib l; wasm2c_lib_instantiate(&l); printf("%lld\n", (long long)w2c_lib_work(&l, 300000000)); 
 int why = setjmp(out); if (why) { printf("crash kept out: %d\n", why); return 0; } w2c_lib_crash(&l, 0x7ffffff0); return 1; }
