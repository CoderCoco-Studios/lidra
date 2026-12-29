#include "_cgo_export.h"

int LIDRA_CALL(int what, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size, int (*ask)(void *, int, const uint8_t *, int64_t, uint8_t **, int64_t *), void *with);

static int ask(void *with, int which, const uint8_t *given, int64_t size, uint8_t **out, int64_t *out_size) {
	return LIDRA_ASK((uintptr_t)with, which, (uint8_t *)given, size, out, out_size);
}

lidra_made LIDRA_GO(int what, uint8_t *given, int64_t size, uintptr_t with) {
	lidra_made made = {0, 0, 0};
	made.how = LIDRA_CALL(what, given, size, &made.bytes, &made.size, ask, (void *)with);
	return made;
}
