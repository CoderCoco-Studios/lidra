#include "shaky.h"

static unsigned int calls;
unsigned int counted(void) { return ++calls; }
void fall(void) { volatile int *nowhere = (int *)0xFFFFFFF0u; *nowhere = 1; }
