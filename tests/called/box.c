#include <stdio.h>
#include <stdlib.h>
#include "box.h"
struct Box { int size; char room[1000]; };
static int open_boxes;
Box *box_new(int size) { Box *it = malloc(sizeof *it); it->size = size; open_boxes++; return it; }
int box_size(Box *it) { return it->size; }
void box_free(Box *it) { open_boxes--; free(it); }
int boxes(void) { return open_boxes; }
char *text_of(int it) { char *text = malloc(20); snprintf(text, 20, "it is %d", it); return text; }
void crash(void) { *(volatile int *)-64 = 1; }
int deep(int it) { return it % 3 ? deep(it + 1) * 3 + it : deep(it + 2) ^ it; }
