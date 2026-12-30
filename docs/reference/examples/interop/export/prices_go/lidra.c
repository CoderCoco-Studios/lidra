#include "_cgo_export.h"

int lidra_94537aef74c13a9a290074dd_call(int what, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size, int (*ask)(void *, int, const uint8_t *, int64_t, uint8_t **, int64_t *), void *with);

static int ask(void *with, int which, const uint8_t *given, int64_t size, uint8_t **out, int64_t *out_size) {
	return lidra_94537aef74c13a9a290074dd_ask((uintptr_t)with, which, (uint8_t *)given, size, out, out_size);
}

lidra_made lidra_94537aef74c13a9a290074dd_go(int what, uint8_t *given, int64_t size, uintptr_t with) {
	lidra_made made = {0, 0, 0};
	made.how = lidra_94537aef74c13a9a290074dd_call(what, given, size, &made.bytes, &made.size, ask, (void *)with);
	return made;
}
