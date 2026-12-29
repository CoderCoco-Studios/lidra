import re,sys
s=open('bench.c').read(); hot=sys.argv[1]=='hot'
G='''
/* One list and one map for every type: what differs is said by a constant. */
typedef struct kind { int64_t size; void (*keep)(const void *); void (*drop)(const void *); bool (*same)(const void *, const void *); uint64_t (*hash)(const void *); } kind;
typedef struct { head head; const kind *of; int64_t count, room; char items[]; } any_list;
typedef struct { head head; const kind *key, *value; int64_t count, used, room, slots, *index; char *entries; } any_map;
#define HOT static %s
#define COLD static __attribute__((noinline))
#define COPY(to, from, of) __builtin_memcpy(to, from, (of)->size)
COLD void g_list_end(head *it) { any_list *l = (any_list *)it; if (l->of->drop) for (int64_t i = 0; i < l->count; i++) l->of->drop(l->items + i * l->of->size); free(l); }
COLD any_list *g_list_room(const kind *of, int64_t room) { any_list *l = room_for(0, of->size, room, sizeof(any_list)); l->head = (head){1, g_list_end}; l->of = of; l->count = 0; l->room = room; return l; }
COLD any_list *g_list_open(const kind *of, any_list *l, int64_t more) {
  int64_t count = l->count + more;
  if (alone(l)) { if (count <= l->room) return l; int64_t room = roomy(count); l = room_for(l, of->size, room, sizeof(any_list)); l->room = room; return l; }
  any_list *c = g_list_room(of, more ? roomy(count) : count); c->count = l->count; memcpy(c->items, l->items, l->count * of->size);
  if (of->keep) for (int64_t i = 0; i < c->count; i++) of->keep(c->items + i * of->size);
  drop(l); return c; }
HOT any_list *g_list_add(const kind *of, any_list *l, const void *item) { if (l->head.count != 1 || l->count == l->room) l = g_list_open(of, l, 1); COPY(l->items + of->size * l->count++, item, of); return l; }
#define EACH(k, v) (16 + (k)->size + (v)->size)
COLD void g_map_end(head *it) { any_map *m = (any_map *)it; const kind *k = m->key, *v = m->value; for (int64_t i = 0; i < m->used; i++) { char *e = m->entries + i * EACH(k, v); if (!((bool *)e)[8]) continue; if (k->drop) k->drop(e + 16); if (v->drop) v->drop(e + 16 + k->size); } free(m->entries); free(m->index); free(m); }
COLD any_map *g_map_room(const kind *k, const kind *v, int64_t room) { any_map *m = make(sizeof *m, g_map_end); m->key = k; m->value = v; m->count = m->used = 0; m->room = room; m->slots = 8; while (m->slots * 3 / 4 < room) m->slots *= 2; m->entries = room ? room_for(0, EACH(k, v), room, 0) : 0; m->index = room_for(0, 8, m->slots, 0); memset(m->index, 0, m->slots * 8); return m; }
HOT int64_t g_map_find(const kind *k, const kind *v, any_map *m, const void *key, uint64_t hash) { for (int64_t slot = hash & (m->slots - 1); m->index[slot]; slot = (slot + 1) & (m->slots - 1)) { char *e = m->entries + (m->index[slot] - 1) * EACH(k, v); if (((bool *)e)[8] && *(uint64_t *)e == hash && k->same(e + 16, key)) return m->index[slot] - 1; } return -1; }
HOT bool g_map_get(const kind *k, const kind *v, any_map *m, const void *key, void *to) { int64_t at = g_map_find(k, v, m, key, k->hash(key)); if (at < 0) return false; COPY(to, m->entries + at * EACH(k, v) + 16 + k->size, v); if (v->keep) v->keep(to); return true; }
COLD any_map *g_map_copy(const kind *k, const kind *v, any_map *m, int64_t more) { any_map *c = g_map_room(k, v, more ? roomy(m->count + more) : m->count); bool own = alone(m); int64_t each = EACH(k, v); for (int64_t i = 0; i < m->used; i++) { char *e = m->entries + i * each; if (!((bool *)e)[8]) continue; int64_t slot = *(uint64_t *)e & (c->slots - 1); while (c->index[slot]) slot = (slot + 1) & (c->slots - 1); memcpy(c->entries + c->used * each, e, each); c->index[slot] = ++c->used; if (own) continue; if (k->keep) k->keep(e + 16); if (v->keep) v->keep(e + 16 + k->size); } c->count = c->used; if (own) m->used = 0; drop(m); return c; }
HOT any_map *g_map_put(const kind *k, const kind *v, any_map *m, const void *key, const void *value) { uint64_t hash = k->hash(key); int64_t at = g_map_find(k, v, m, key, hash); if (!alone(m) || (at < 0 && m->used == m->room)) { m = g_map_copy(k, v, m, at < 0); if (at >= 0) at = g_map_find(k, v, m, key, hash); } int64_t each = EACH(k, v);
  if (at >= 0) { char *e = m->entries + at * each; if (v->drop) v->drop(e + 16 + k->size); if (k->drop) k->drop(key); COPY(e + 16 + k->size, value, v); return m; }
  int64_t slot = hash & (m->slots - 1); while (m->index[slot]) slot = (slot + 1) & (m->slots - 1); char *e = m->entries + m->used * each; *(uint64_t *)e = hash; ((bool *)e)[8] = true; COPY(e + 16, key, k); COPY(e + 16 + k->size, value, v); m->index[slot] = ++m->used; m->count++; return m; }
static void kt_keep(const void *p) { keep(*(text *const *)p); }
static void kt_drop(const void *p) { drop(*(text *const *)p); }
static bool kt_same(const void *a, const void *b) { return text_same(*(text *const *)a, *(text *const *)b); }
static uint64_t kt_hash(const void *p) { return hash_Text(*(text *const *)p); }
static const kind k_int = {8}, k_text = {8, kt_keep, kt_drop, kt_same, kt_hash};
''' % ('__attribute__((always_inline)) inline' if hot else '__attribute__((noinline))')
def rep(name,body):
    global s
    s,n=re.subn(r'(?ms)^(static[^\n]*\b'+name+r'\([^\n]*\) \{)\n.*?^\}',lambda m:m[1]+body+'}',s); assert n==1,(name,n)
s=s.replace('struct List_Int { head head;','struct List_Int { head head; const void *of;').replace('struct Map_Text_Int { head head;','struct Map_Text_Int { head head; const void *a, *b;')
rep('list_room_Int','return (void *)g_list_room(&k_int, room);')
rep('list_add_Int','return (void *)g_list_add(&k_int, (void *)list, &item);')
rep('map_room_Text_Int','return (void *)g_map_room(&k_text, &k_int, room);')
rep('map_get_Text_Int','T_Option_Int f = {0}; f.has = g_map_get(&k_text, &k_int, (void *)map, &key, &f.value); return f;')
rep('map_put_Text_Int','return (void *)g_map_put(&k_text, &k_int, (void *)map, &key, &value);')
i=s.index('static inline void drop_Int(T_Int it) {'); s=s[:i]+G+s[i:]
open(sys.argv[1]+'.c','w').write(s)
