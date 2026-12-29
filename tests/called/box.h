typedef struct Box Box;
Box *box_new(int size);
int box_size(Box *it);
void box_free(Box *it);
int boxes(void);
char *text_of(int it);
void crash(void);
int deep(int it);
