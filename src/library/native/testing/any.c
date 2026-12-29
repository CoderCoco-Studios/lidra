//// chosen
/* The choices behind the values a `for any` test tries: made up while looking for
   values that fail, and used again to look for simpler ones. A smaller choice
   always makes a simpler value, and 0 the simplest.
   @spec STR-064, STR-067, STR-068 */
static _Thread_local struct chosen {
  uint64_t *at, seed;
  int64_t count, room, next;
  /* How many ways the types with a few fixed values can be put together, how many
     of them were asked for one, and the turn it is. */
  uint64_t rows, turn;
  int64_t picks;
  bool again, simplest;
  int extreme, deep;
  /* For data that a test only needs some of: 1 for plain values, 2 for others, since
     the plain ones broke a rule. Which levels have their one item, and how a test
     would give the value that is being made. */
  int plain;
  uint64_t went;
  const char *form;
} chosen, chosen_before;
//// plain_start
/* From here on, values are plain ones, and the same each time.
   @spec TESTLIB-001 */
static void plain_start(const char *form) {
  chosen_before = chosen;
  chosen = (struct chosen){.plain = 1, .form = form, .rows = 1};
}
//// plain_end
static void plain_end(void) { chosen = chosen_before; }
//// plain_fails
/* @spec TESTLIB-003 */
static _Noreturn void plain_fails(const char *rule) {
  const char *form = chosen.form;
  plain_end();
  raised(caller, "%s: no plain value was found that keeps rule %s\ntry: %s", caller->where, rule, form);
}
//// any_plain
/* A plain number, or one a little or a lot further on. */
static int64_t any_plain(int64_t plain, int64_t most) {
  if (chosen.plain == 1) return plain > most ? most : plain;
  static const uint64_t far[] = {5, 20, 200, 20000, 0};
  uint64_t room = (uint64_t)most - plain, wish = far[any_random(5)];
  if (plain >= most) return most;
  return (uint64_t)plain + any_random(wish && wish < room ? wish : room);
}
//// any_random
/* A number from a fixed row that only looks random. */
static uint64_t any_random(uint64_t below) {
  uint64_t made = (chosen.seed += 0x9e3779b97f4a7c15);
  made = (made ^ made >> 30) * 0xbf58476d1ce4e5b9;
  made = (made ^ made >> 27) * 0x94d049bb133111eb;
  made ^= made >> 31;
  return below ? made % below : made;
}
//// any_vary
/* Which parts of a value give way when plain ones break its rule: each alone at first,
   so that the others stay plain, and then all. */
static void any_vary(int tries, int plain, int part, int parts) {
  if (chosen.plain) chosen.plain = tries && (tries > 500 || (tries - 1) % parts == part) ? 2 : plain;
}
//// any_choice
/* A choice from 0 to `most`, which is `wish` when nothing else decides it. */
static uint64_t any_choice(uint64_t most, uint64_t wish) {
  if (chosen.plain) return chosen.plain == 1 ? 0 : wish > most ? most : wish;
  if (chosen.again) {
    uint64_t made = chosen.next < chosen.count ? chosen.at[chosen.next] : 0;
    chosen.next++;
    return made > most ? most : made;
  }
  uint64_t made = chosen.simplest ? 0 : wish > most ? most : wish;
  if (chosen.next == chosen.room) {
    chosen.room = roomy(chosen.room);
    chosen.at = room_for(chosen.at, sizeof(uint64_t), chosen.room, 0);
  }
  chosen.at[chosen.next++] = made;
  chosen.count = chosen.next;
  return made;
}
//// any_row
/* One of a few fixed values. Turn after turn, each is tried with each of the others.
   @spec TEST-035 */
static uint64_t any_row(uint64_t many) {
  uint64_t wish = chosen.turn / chosen.rows % many;
  chosen.rows *= many, chosen.picks++;
  return any_choice(many - 1, wish);
}
//// any_more
/* Whether a text or collection goes on. */
static bool any_more(void) {
  if (chosen.plain) {
    uint64_t level = 1ull << (chosen.deep & 63);
    bool more = chosen.deep <= 4 && (chosen.plain == 1 ? !(chosen.went & level) : any_random(4) > 0);
    chosen.went = more ? chosen.went | level : chosen.went & ~level;
    return more;
  }
  return chosen.deep <= 4 && any_choice(1, any_random(6) > 0);
}
//// any_place
/* How far a number is from the simplest one, which has `below` numbers under it
   and `above` over it, and whether it is lower. */
static uint64_t any_place(uint64_t below, uint64_t above, bool *lower) {
  if (chosen.plain) {
    *lower = chosen.plain == 2 && below && (!above || !any_random(4));
    return any_plain(1, *lower ? below : above);
  }
  int extreme = chosen.extreme;
  chosen.extreme = 0;
  bool lowers = any_choice(1, extreme ? extreme == 2 : any_random(2));
  *lower = below && (lowers || !above);
  uint64_t most = *lower ? below : above;
  uint64_t how = extreme ? 6 : any_random(16);
  return any_choice(most, how < 5 ? any_random(10) : how == 5 ? 0 : how == 6 ? most : how < 12 ? any_random(1000) : any_random(most == UINT64_MAX ? 0 : most + 1));
}
//// any_second
/* A second between two others, now and then with a part of one. */
static decimal any_second(int64_t from, int64_t to) {
  decimal made = decimal_of(any_int(from, to));
  int64_t part = any_choice(1, any_random(4) == 0) ? any_int(0, 999) : 0;
  return part ? add(made, tidy(part, -3, 0), 0) : made;
}
//// any_int
/* A whole number between two others. */
static int64_t any_int(int64_t from, int64_t to) {
  int64_t simplest = from > 0 ? from : to < 0 ? to : 0;
  bool lower = false;
  uint64_t far = any_place((uint64_t)simplest - from, (uint64_t)to - simplest, &lower);
  return lower ? (uint64_t)simplest - far : (uint64_t)simplest + far;
}
//// any_decimal
static decimal any_decimal(void) {
  int64_t digits = any_int(-1000000000, 1000000000);
  return tidy(digits < 0 ? -(wide)digits : digits, -(int)any_choice(4, any_random(5)), digits < 0);
}
//// any_float
static double any_float(void) {
  int64_t whole = any_int(-1000000000, 1000000000);
  return whole / (double)(1 << any_choice(4, any_random(5)));
}
//// any_letters
/* Letters that programs often get wrong, after a few that they do not. */
static text *any_letters(void) {
  static const char *const letters[] = {
    "a", "b", "c", "z", "A", "Z", "0", "1", "9", " ", "-", ".", ",", "_", "/", ":", "'", "\"", "\\", "{", "}", "\n", "\t", "\xc3\xa9", "\xc3\x9f", "\xce\xa3",
    "e\xcc\x81", "\xe6\xbc\xa2", "\xd9\x85", "\xf0\x9f\x98\x80", "\xf0\x9f\x91\xa9\xe2\x80\x8d\xf0\x9f\x9a\x80", "\xe2\x80\xaf",
  };
  text *made = text_room(8);
  if (chosen.plain) {
    made = text_say(made, "text");
    /* Shorter and longer ones, and ones with a digit or a capital. */
    if (chosen.plain == 2) {
      if (!any_random(2)) made = text_room(16);
      for (uint64_t left = any_random(12); left; left--) made = text_put(made, &"abcxyzABZ0123456789"[any_random(19)], 1);
    }
    return made;
  }
  while (any_more()) made = text_say(made, letters[any_choice(sizeof letters / sizeof *letters - 1, any_random(sizeof letters / sizeof *letters))]);
  return made;
}
//// any_bytes
static text *any_bytes(void) {
  if (chosen.plain) return any_letters();
  text *made = text_room(8);
  while (any_more()) {
    char byte = any_int(0, 255);
    made = text_put(made, &byte, 1);
  }
  return made;
}
//// other_choices
/* The values made so far break a rule, so others are chosen in their place.
   @spec STR-065 */
static void other_choices(int64_t start, int *tries, const char *rule) {
  if (chosen.plain) {
    chosen.plain = 2;
    if (++*tries > 1000) plain_fails(rule);
    return;
  }
  if (chosen.again || ++*tries > 1000) longjmp(after_try, 2);
  chosen.next = start;
  chosen.simplest = false;
}
//// any_try
/* Tries the values that the choices make. Gives 0 if they are none that keep
   their rules, 1 if the test passes, and 2 if it does not. */
static int any_try(bool (*probe)(void)) {
  chosen.next = 0;
  chosen.deep = 0;
  chosen.rows = 1, chosen.picks = 0;
  depth = 0;
  start_limit();
  if (before_try) before_try();
  trying = true;
  volatile int result = 0;
  int how = setjmp(after_try);
  if (!how) {
    result = probe() && !failed ? 1 : 2;
    if (result == 1 && before_pass) before_pass();
  }
  else if (how == 1) result = 2;
  trying = acting = is_ending = false;
  ending = 0;
  if (failed) drop(failed);
  failed = 0;
  end_test();
  return result;
}
//// any_fails
/* Whether these choices fail too. If so, they are the ones kept. */
static bool any_fails(bool (*probe)(void), uint64_t *at, int64_t count) {
  uint64_t *old = chosen.at;
  int64_t old_count = chosen.count;
  chosen.at = at;
  chosen.count = count;
  if (any_try(probe) == 2) {
    if (chosen.next < chosen.count) chosen.count = chosen.next;
    free(old);
    return true;
  }
  free(at);
  chosen.at = old;
  chosen.count = old_count;
  return false;
}
//// any_simpler
/* Looks for simpler choices that still fail: fewer, then smaller. */
static void any_simpler(bool (*probe)(void)) {
  chosen.again = true;
  bool better = true;
  for (int left = 4000; better && left > 0;) {
    better = false;
    for (int64_t size = 16; size; size /= 2) {
      for (int64_t from = chosen.count - size; from >= 0 && left-- > 0; from--) {
        if (from + size > chosen.count) continue;
        uint64_t *fewer = room_for(0, sizeof(uint64_t), chosen.count, 0);
        memcpy(fewer, chosen.at, from * sizeof(uint64_t));
        memcpy(fewer + from, chosen.at + from + size, (chosen.count - from - size) * sizeof(uint64_t));
        if (any_fails(probe, fewer, chosen.count - size)) better = true;
      }
    }
    for (int64_t at = 0; at < chosen.count; at++) {
      /* Every number below `low` is known, or guessed, not to fail. */
      uint64_t low = 0;
      for (; low < 8 && at < chosen.count && low < chosen.at[at] && left-- > 0; low++) {
        uint64_t *smaller = room_for(0, sizeof(uint64_t), chosen.count, 0);
        memcpy(smaller, chosen.at, chosen.count * sizeof(uint64_t));
        smaller[at] = low;
        if (any_fails(probe, smaller, chosen.count)) better = true;
      }
      while (at < chosen.count && low < chosen.at[at] && left-- > 0) {
        uint64_t *smaller = room_for(0, sizeof(uint64_t), chosen.count, 0);
        memcpy(smaller, chosen.at, chosen.count * sizeof(uint64_t));
        uint64_t half = low + (chosen.at[at] - low) / 2;
        smaller[at] = half;
        if (any_fails(probe, smaller, chosen.count)) better = true;
        else low = half + 1;
      }
    }
  }
}
//// any_seed
/* The number that the last values came from, unless it is one that every run tries. */
static text *any_seed(void) { return getenv("LIDRA_SEED") ? text_add_int(text_room(20), chosen.turn) : 0; }
//// any_turn
/* Gets ready to make up values. The first few of a usual run are the simplest and
   the most extreme. */
static void any_turn(int64_t seed, int64_t usual) {
  chosen.again = false;
  chosen.count = 0;
  chosen.seed = chosen.turn = seed;
  chosen.simplest = usual == 0;
  chosen.extreme = usual == 1 || usual == 2 ? usual : 0;
}
//// for_any
/* Tries 100 values, or as many as the tool says, from the number it says. Gives 0 if none keep their rules, 1 if the test passes for
   all, and 2 with the choices of the simplest that fail.
   @spec STR-064, TESTLIB-042 */
static int for_any(bool (*probe)(void)) {
  const char *many = getenv("LIDRA_TRIES"), *first = getenv("LIDRA_SEED");
  int64_t tries = many ? atoll(many) : 100, from = first ? atoll(first) : 0;
  for (int64_t turn = 0; turn < tries; turn++) {
    any_turn(from + turn, first ? -1 : turn);
    int result = any_try(probe);
    if (!result) return 0;
    if (result == 2) {
      any_simpler(probe);
      chosen.next = chosen.deep = 0;
      return 2;
    }
    if (chosen.picks && chosen.picks == chosen.count && (uint64_t)turn + 1 >= chosen.rows) break;
  }
  return other_orders ? other_orders(probe) : 1;
}
