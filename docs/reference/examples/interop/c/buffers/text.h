#include <stddef.h>

/* A new text in capitals. The caller frees it with free. */
char *shout(const char *text);

/* The sum of some bytes. */
unsigned int checksum(const unsigned char *data, size_t size);

/* Writes up to room bytes of a greeting into the buffer, and says how many. */
size_t greeting(unsigned char *into, size_t room);

struct point { double x; double y; };
struct point mirrored(struct point at);

enum level { LOW, HIGH = 5 };
enum level raised(enum level from);

/* Any number of inputs: cannot be called directly. */
int total(int count, ...);
