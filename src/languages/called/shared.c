/* The library for a language that finds functions in it by name, while the program runs. */
#include <stdint.h>
#include <stdlib.h>
int LIDRA_CALL(int what, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size, int (*ask)(void *, int, const uint8_t *, int64_t, uint8_t **, int64_t *), void *with);

#ifdef _WIN32
#define OFFERED __declspec(dllexport)
#else
#define OFFERED __attribute__((visibility("default")))
#endif
OFFERED int lidra_call(int what, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size, int (*ask)(void *, int, const uint8_t *, int64_t, uint8_t **, int64_t *), void *with) { return LIDRA_CALL(what, in, size, out, out_size, ask, with); }
OFFERED void *lidra_room(int64_t size) { return malloc(size + 1); }
OFFERED void lidra_free(void *it) { free(it); }
