/* Calls step for each number below count and adds up what it gives.
   A result below 0 stops it, and sum_each gives -1. */
int sum_each(int count, int (*step)(int n));

/* The same, with a pointer that is handed back to step. */
int sum_each_with(int count, int (*step)(void *data, int n), void *data);

typedef struct bell bell;
bell *bell_new(void);
void bell_free(bell *it);

/* Keeps run, and calls it at every ring from then on. */
void bell_on_ring(bell *it, void (*run)(int times));
int bell_ring(bell *it);
