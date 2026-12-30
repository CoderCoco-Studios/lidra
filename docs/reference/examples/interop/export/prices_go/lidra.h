/* How Go calls the library, whose functions work with blocks of bytes. */
#include <stdint.h>
#include <stdlib.h>

/* How a call ended, and what it gave, which the caller frees. */
typedef struct {
	uint8_t *bytes;
	int64_t size;
	int how;
} lidra_made;

lidra_made lidra_94537aef74c13a9a290074dd_go(int what, uint8_t *given, int64_t size, uintptr_t with);
