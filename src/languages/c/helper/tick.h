/* What the C made from a library's WebAssembly looks at while it runs: where the
   stack ends, and now and then whether the call is to stop. */
#include <stdint.h>
extern _Thread_local char *lidra_floor;
extern _Thread_local int lidra_left;
void lidra_look(void);
#ifdef __wasm__
/* Its host gives a program about 1 MB for calls, and ends it where that is used up. */
#define WASM_RT_MAX_CALL_STACK_DEPTH 2500
#else
#define WASM_RT_MAX_CALL_STACK_DEPTH ((char *)__builtin_frame_address(0) < lidra_floor ? 0u : ~0u)
#endif
#define LIDRA_TICK if (__builtin_expect(--lidra_left < 0, 0)) lidra_look();
