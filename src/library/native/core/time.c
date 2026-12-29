//// form_part
/* A part of a form: its name, where its number stands among the slots, and how it is written.
   `D` is digits, at most `most` of them and `least` when written, `N` a name from a list. */
typedef struct { const char *name; int slot; char kind; int least, most; } form_part;
static const form_part form_parts[] = {
  {"year", 0, 'D', 4, 4}, {"short_year", 0, 'Y', 2, 2},
  {"month", 1, 'D', 1, 2}, {"padded_month", 1, 'D', 2, 2}, {"month_name", 1, 'M', 0, 0}, {"short_month", 1, 'M', 0, 3},
  {"day", 2, 'D', 1, 2}, {"padded_day", 2, 'D', 2, 2}, {"nth_day", 2, 'T', 1, 2},
  {"weekday", 3, 'W', 0, 0}, {"short_weekday", 3, 'W', 0, 3},
  {"week_year", 4, 'D', 4, 4}, {"week", 5, 'D', 1, 2}, {"quarter", 6, 'D', 1, 1}, {"day_of_year", 7, 'D', 1, 3},
  {"hour", 8, 'D', 1, 2}, {"padded_hour", 8, 'D', 2, 2}, {"hour_12", 8, 'H', 1, 2}, {"am_pm", 8, 'A', 0, 0},
  {"minute", 9, 'D', 2, 2}, {"second", 10, 'D', 2, 2}, {"millisecond", 11, 'D', 3, 3},
  {"offset", 12, 'O', 0, 0}, {"zone", 13, 'Z', 0, 0},
};
static const char *const form_months[] = {"January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"};
static const char *const form_weekdays[] = {"Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"};
//// form_next
/* The next piece of a form: a part, or letters that stand for themselves, `size` of them from `at`.
   The checker has seen that every word is a part and every quote is closed. */
static const form_part *form_next(text *form, int64_t *place, const char **at, int64_t *size) {
  const char *start = form->at + *place, *end = form->at + form->size, *stop = start;
  if (*start == '\'') {
    while (++stop < end && *stop != '\'') {}
    *at = start + 1, *size = stop - start - 1;
    *place = stop + 1 - form->at;
    return 0;
  }
  while (stop < end && ((*stop >= 'a' && *stop <= 'z') || (stop > start && (*stop == '_' || (*stop >= '0' && *stop <= '9'))))) stop++;
  for (size_t i = 0; stop > start && i < sizeof form_parts / sizeof *form_parts; i++)
    if (strlen(form_parts[i].name) == (size_t)(stop - start) && !memcmp(form_parts[i].name, start, stop - start)) return *place = stop - form->at, &form_parts[i];
  *at = start, *size = 1, ++*place;
  return 0;
}
//// form_ending
static const char *form_ending(int64_t day) {
  if (day / 10 == 1) return "th";
  return day % 10 == 1 ? "st" : day % 10 == 2 ? "nd" : day % 10 == 3 ? "rd" : "th";
}
//// form_write
/* @spec TIME-050 */
static text *form_write(text *form, T_List_Int slots, text *zone) {
  text *made = text_room(form->size);
  for (int64_t place = 0; place < form->size;) {
    const char *at;
    int64_t size;
    const form_part *part = form_next(form, &place, &at, &size);
    if (!part) {
      made = text_put(made, at, size);
      continue;
    }
    if (part->kind == 'Z') {
      made = text_add(made, zone);
      continue;
    }
    int64_t n = slots->items[part->slot];
    char said[40];
    switch (part->kind) {
    case 'Y': n %= 100; /* Falls through. */
    case 'D': snprintf(said, sizeof said, "%0*lld", part->least, (long long)n); break;
    case 'M': snprintf(said, sizeof said, "%.*s", part->most ? part->most : 20, form_months[n - 1]); break;
    case 'W': snprintf(said, sizeof said, "%.*s", part->most ? part->most : 20, form_weekdays[n]); break;
    case 'T': snprintf(said, sizeof said, "%lld%s", (long long)n, form_ending(n)); break;
    case 'H': snprintf(said, sizeof said, "%lld", (long long)((n + 11) % 12 + 1)); break;
    case 'A': snprintf(said, sizeof said, "%s", n < 12 ? "AM" : "PM"); break;
    default: snprintf(said, sizeof said, "%c%02d:%02d", n < 0 ? '-' : '+', (int)((n < 0 ? -n : n) / 3600), (int)((n < 0 ? -n : n) / 60 % 60));
    }
    made = text_say(made, said);
  }
  return made;
}
//// form_same
/* Whether these letters come next, capital or small. */
static bool form_same(const char *at, const char *end, const char *word, int64_t size) {
  if (end - at < size) return false;
  for (int64_t i = 0; i < size; i++)
    if ((at[i] | 32) != (word[i] | 32)) return false;
  return true;
}
//// form_read
/* The number of each slot, or nothing at all when the text has another form.
   @spec TIME-051 */
static T_List_Int form_read(text *form, text *from) {
  enum { SLOTS = 13, NONE = -1000000 };
  int64_t slots[SLOTS], half = -1, twelve = -1;
  for (int i = 0; i < SLOTS; i++) slots[i] = NONE;
  const char *it = from->at, *end = from->at + from->size;
  bool fits = true;
  for (int64_t place = 0; fits && place < form->size;) {
    const char *at;
    int64_t size, n = 0;
    const form_part *part = form_next(form, &place, &at, &size);
    if (!part) {
      fits = end - it >= size && !memcmp(it, at, size);
      if (fits) it += size;
      continue;
    }
    if (part->most && !strchr("MW", part->kind)) {
      int count = 0;
      while (count < part->most && it < end && *it >= '0' && *it <= '9') n = n * 10 + *it++ - '0', count++;
      fits = count && (count == part->most || (part->most < 3 && part->kind != 'Y') || part->slot == 7);
    }
    switch (part->kind) {
    case 'Y': n += n < 69 ? 2000 : 1900; break;
    case 'M':
    case 'W': {
      const char *const *names = part->kind == 'M' ? form_months : form_weekdays;
      int count = part->kind == 'M' ? 12 : 7, found = 0;
      int64_t size = 0;
      while (found < count && !form_same(it, end, names[found], size = part->most ? part->most : (int64_t)strlen(names[found]))) found++;
      fits = found < count;
      if (fits) it += size;
      n = part->kind == 'M' ? found + 1 : found;
      break;
    }
    case 'T':
      fits = fits && form_same(it, end, form_ending(n), 2);
      it += fits ? 2 : 0;
      break;
    case 'H':
      fits = fits && n >= 1 && n <= 12 && (twelve < 0 || twelve == n);
      twelve = n;
      continue;
    case 'A': {
      int64_t given = form_same(it, end, "AM", 2) ? 0 : form_same(it, end, "PM", 2) ? 1 : -1;
      fits = given >= 0 && (half < 0 || half == given);
      half = given;
      it += fits ? 2 : 0;
      continue;
    }
    case 'O':
      if (it < end && *it == 'Z') {
        it++;
        break;
      }
      fits = end - it >= 6 && (*it == '+' || *it == '-') && it[3] == ':';
      for (int i = 1; fits && i < 6; i++) fits = i == 3 || (it[i] >= '0' && it[i] <= '9');
      if (!fits) break;
      n = ((it[1] - '0') * 10 + it[2] - '0') * 3600 + ((it[4] - '0') * 10 + it[5] - '0') * 60;
      fits = n < 86400 && it[4] < '6';
      if (*it == '-') n = -n;
      it += 6;
      break;
    }
    int64_t *slot = &slots[part->slot];
    fits = fits && (*slot == NONE || *slot == n);
    *slot = n;
  }
  if (twelve > 0 && half >= 0) {
    int64_t hour = twelve % 12 + half * 12;
    fits = fits && (slots[8] == NONE || slots[8] == hour);
    slots[8] = hour;
  }
  if (!fits || it != end) return list_room_Int(0);
  T_List_Int made = list_room_Int(SLOTS);
  for (int i = 0; i < SLOTS; i++) made->items[i] = slots[i];
  made->count = SLOTS;
  return made;
}
//// shape_of_Zone
/* How far a place's clocks are from UTC, in seconds, from each moment on. The first
   step is from the start of time.
   @spec TIME-020 */
struct Zone { head head; char name[72]; int64_t count; struct zone_step { int64_t from, gap; } steps[]; };
//// end_Zone
static void end_Zone(head *it) { free(it); }
//// LAST_YEAR
/* Rules that go on for ever are worked out up to this year. */
enum { LAST_YEAR = 2500 };
//// zone_room
static T_Zone zone_room(int64_t count) {
  T_Zone made = make(sizeof(struct Zone) + count * sizeof(struct zone_step), end_Zone);
  *made->name = 0;
  return made;
}
//// zone_fixed
static T_Zone zone_fixed(int64_t hours, int64_t minutes, const site *at) {
  int64_t gap = hours * 60 + (hours < 0 && minutes > 0 ? -minutes : minutes);
  if (hours < -23 || hours > 23 || minutes < -59 || minutes > 59) bug(at, at->code, " is a day or more from UTC");
  T_Zone made = zone_room(1);
  made->count = 1;
  made->steps[0] = (struct zone_step){INT64_MIN, gap * 60};
  int64_t size = gap < 0 ? -gap : gap;
  snprintf(made->name, sizeof made->name, "%c%02d:%02d", gap < 0 ? '-' : '+', (int)(size / 60), (int)(size % 60));
  return made;
}
//// zone_name
/* @spec TIME-068 */
static text *zone_name(T_Zone zone) { return text_say(text_room(0), zone->name); }
//// zone_utc
static T_Zone zone_utc(void) {
  T_Zone made = zone_fixed(0, 0, 0);
  snprintf(made->name, sizeof made->name, "UTC");
  return made;
}
//// zone_step_at
static int64_t zone_step_at(T_Zone zone, int64_t moment) {
  int64_t low = 0, high = zone->count;
  while (high - low > 1) {
    int64_t middle = (low + high) / 2;
    if (zone->steps[middle].from <= moment) low = middle;
    else high = middle;
  }
  return low;
}
//// zone_gap
static int64_t zone_gap(T_Zone zone, int64_t moment) { return zone->steps[zone_step_at(zone, moment)].gap; }
//// zone_moment
/* The first moment when clocks show this, or for an hour that they leave out, when
   they would have if they had not yet moved.
   @spec TIME-021 */
static int64_t zone_moment(T_Zone zone, int64_t local) {
  int64_t near = zone_step_at(zone, local), step = near < 2 ? 0 : near - 2;
  for (; step < zone->count; step++) {
    int64_t moment = local - zone->steps[step].gap;
    if (step + 1 == zone->count || moment < zone->steps[step + 1].from) {
      if (step && moment < zone->steps[step].from) moment = local - zone->steps[step - 1].gap;
      return moment;
    }
  }
  return local;
}
//// day_of
/* The days from 1 January 1970, with months from 1. */
static int64_t day_of(int64_t year, int64_t month, int64_t day) {
  year -= month <= 2;
  int64_t of_year = (153 * (month + (month > 2 ? -3 : 9)) + 2) / 5 + day - 1;
  return year * 365 + year / 4 - year / 100 + year / 400 + of_year - 719468;
}
//// day_parts
/* The year, month and day that many days after 1 January 1970. */
static T_List_Int day_parts(int64_t day) {
  int64_t whole = day + 719468, era = whole / 146097, left = whole % 146097;
  int64_t year = (left - left / 1460 + left / 36524 - left / 146096) / 365, of_year = left - (year * 365 + year / 4 - year / 100);
  int64_t month = (5 * of_year + 2) / 153;
  T_List_Int made = list_room_Int(3);
  made->count = 3;
  made->items[2] = of_year - (153 * month + 2) / 5 + 1;
  made->items[1] = month < 10 ? month + 3 : month - 9;
  made->items[0] = year + era * 400 + (month >= 10);
  return made;
}
//// rule_number
static int64_t rule_number(const char **at) {
  int64_t made = 0;
  for (int i = 0; **at >= '0' && **at <= '9' && i < 6; i++) made = made * 10 + *(*at)++ - '0';
  return made;
}
//// rule_time
/* `[+-]hours[:minutes[:seconds]]` in seconds. */
static int64_t rule_time(const char **at) {
  int sign = **at == '-' ? -1 : 1;
  if (**at == '-' || **at == '+') ++*at;
  int64_t made = rule_number(at) * 3600;
  if (**at == ':') ++*at, made += rule_number(at) * 60;
  if (**at == ':') ++*at, made += rule_number(at);
  return sign * made;
}
//// rule_name
static bool rule_name(const char **at) {
  const char *from = *at;
  if (**at == '<') {
    while (**at && **at != '>') ++*at;
    return *(*at) && *(*at)++ == '>';
  }
  while ((**at | 32) >= 'a' && (**at | 32) <= 'z') ++*at;
  return *at - from >= 3;
}
//// rule_day
/* The start of the day of a year that a rule names, and the time after it. */
static int64_t rule_day(const char **at, int64_t year) {
  int64_t first = day_of(year, 1, 1), day;
  if (**at == ',') ++*at;
  if (**at == 'M') {
    ++*at;
    int64_t month = rule_number(at);
    if (**at) ++*at;
    int64_t week = rule_number(at);
    if (**at) ++*at;
    int64_t weekday = rule_number(at), start = day_of(year, month, 1), next = month == 12 ? day_of(year + 1, 1, 1) : day_of(year, month + 1, 1);
    /* 1 January 1970 was a Thursday, and Sunday is 0. */
    day = start + (weekday - (start + 4) % 7 + 7) % 7 + 7 * (week - 1);
    while (day >= next) day -= 7;
  } else if (**at == 'J') {
    ++*at;
    int64_t count = rule_number(at);
    day = first + count - 1 + (count >= 60 && day_of(year, 3, 1) - first == 60);
  } else day = first + rule_number(at);
  int64_t time = 7200;
  if (**at == '/') ++*at, time = rule_time(at);
  return day * 86400 + time;
}
//// zone_rule
/* Adds what a rule in the form of POSIX says from a year on, or gives false when it
   is not one. */
static bool zone_rule(T_Zone *zone, const char *at, int64_t year) {
  if (!rule_name(&at) || !(*at == '-' || *at == '+' || (*at >= '0' && *at <= '9'))) return false;
  int64_t usual = -rule_time(&at), summer = usual + 3600;
  T_Zone made = *zone;
  if (!made->count) made->steps[made->count++] = (struct zone_step){INT64_MIN, usual};
  if (!*at) return true;
  if (!rule_name(&at)) return false;
  if (*at && *at != ',') summer = -rule_time(&at);
  if (!*at) at = ",M3.2.0,M11.1.0";
  for (; year <= LAST_YEAR; year++) {
    const char *rule = at;
    struct zone_step two[2];
    two[0].gap = summer, two[0].from = rule_day(&rule, year) - usual;
    two[1].gap = usual, two[1].from = rule_day(&rule, year) - summer;
    bool south = two[1].from < two[0].from;
    for (int i = 0; i < 2; i++) {
      struct zone_step *last = &made->steps[made->count - 1], *next = &two[i ^ south];
      if (next->from > last->from && next->gap != last->gap) made->steps[made->count++] = *next;
    }
  }
  return true;
}
//// zone_read
/* The form of these files is in RFC 9636. */
static T_Zone zone_read(const unsigned char *at, int64_t size) {
#define NUMBER(from, bytes) ({ uint64_t n = 0; for (int k = 0; k < (bytes); k++) n = n << 8 | (from)[k]; (bytes) == 4 ? (int64_t)(int32_t)n : (int64_t)n; })
  const unsigned char *end = at + size;
  int64_t counts[6], wide = 4;
  for (int part = 0; part < 2; part++) {
    if (end - at < 44 || memcmp(at, "TZif", 4)) return 0;
    for (int i = 0; i < 6; i++) counts[i] = NUMBER(at + 20 + 4 * i, 4);
    int64_t body = counts[3] * (wide + 1) + counts[4] * 6 + counts[5] + counts[2] * (wide + 4) + counts[1] + counts[0];
    bool last = part || at[4] < '2';
    at += 44;
    if (body < 0 || end - at < body || !counts[4]) return 0;
    if (last) break;
    at += body, wide = 8;
  }
  int64_t count = counts[3];
  const unsigned char *which = at + count * wide, *kinds_at = which + count, *rule = kinds_at + counts[4] * 6 + counts[5] + counts[2] * (wide + 4) + counts[1] + counts[0];
  T_Zone made = zone_room(count + 1 + 2 * (LAST_YEAR - 1900));
  made->count = 1;
  made->steps[0] = (struct zone_step){INT64_MIN, NUMBER(kinds_at, 4)};
  for (int64_t i = 0; i < count; i++) {
    int kind = which[i];
    if (kind >= counts[4]) return drop(made), (T_Zone)0;
    made->steps[made->count++] = (struct zone_step){NUMBER(at + i * wide, wide), NUMBER(kinds_at + 6 * kind, 4)};
  }
  if (wide == 8 && end - rule > 2 && *rule == '\n') {
    char text[200];
    int64_t length = end - rule - 2;
    if (length < (int64_t)sizeof text) {
      memcpy(text, rule + 1, length);
      text[length] = 0;
      int64_t from = count ? made->steps[count].from / 31556952 + 1970 : 1970;
      zone_rule(&made, text, from < 1970 ? 1970 : from);
    }
  }
  return made;
#undef NUMBER
}
//// zone_file
static T_Zone zone_file(const char *path) {
  FILE *file = fopen(path, "rb");
  if (!file) return 0;
  static const int64_t most = 1 << 20;
  unsigned char *held = malloc(most);
  int64_t size = held ? (int64_t)fread(held, 1, most, file) : 0;
  fclose(file);
  T_Zone made = zone_read(held, size);
  free(held);
  return made;
}
//// zone_named
static T_Zone zone_named(const char *name) {
  char path[600];
  if (!*name || *name == '/' || strstr(name, "..") || strlen(name) > 200) return 0;
  static const char *const places[] = {"/usr/share/zoneinfo", "/usr/lib/zoneinfo", "/usr/share/lib/zoneinfo", "/etc/zoneinfo"};
  for (int i = 0; i < 4; i++) {
    snprintf(path, sizeof path, "%s/%s", places[i], name);
    T_Zone made = zone_file(path);
    if (made) return snprintf(made->name, sizeof made->name, "%s", name), made;
  }
  return 0;
}
//// clock_zone_of
/* @spec TIME-031 */
static T_Option_Zone clock_zone_of(T_Clock clock, text *name) {
  if ((int64_t)strlen(name->at) != name->size) return (T_Option_Zone){0};
  T_Zone made = zone_named(name->at);
  return (T_Option_Zone){made != 0, made};
}
//// zone_here
static T_Zone zone_here(void) { return zone_file("/etc/localtime"); }
//// clock_zone
static T_Zone clock_zone(T_Clock clock) {
  if (clock->mocked) return keep(clock->zone), clock->zone;
  const char *name = getenv("TZ");
  T_Zone made = 0;
  char *link = 0;
  if (name) {
    if (*name == ':') name++;
    made = *name == '/' ? zone_file(name) : zone_named(name);
    if (made && *name == '/') link = strdup(name);
    if (!made && *name) {
      made = zone_room(1 + 2 * (LAST_YEAR - 1900));
      made->count = 0;
      if (!zone_rule(&made, name, 1970)) drop(made), made = 0;
    }
  } else if ((made = zone_here())) link = realpath("/etc/localtime", 0);
  /* The system's own zone is a file among the others, whose place there is its name. */
  const char *place = link ? strstr(link, "zoneinfo/") : 0;
  if (made && !*made->name) snprintf(made->name, sizeof made->name, "%s", place ? place + 9 : name && *name != '/' ? name : "local");
  free(link);
  return made ? made : zone_utc();
}
//// clock_now
/* @spec TIME-030, TIME-032 */
static decimal clock_now(T_Clock clock) {
  if (clock->mocked) {
    decimal start = {(wide)clock->start[0] << 64 | clock->start[1], (int)clock->start[2], (int)clock->start[3]}, moved = decimal_of(mock_now - clock->made_at);
    if (moved.digits) moved.power -= 9;
    return add(start, moved, 0);
  }
  struct timespec now;
  clock_gettime(CLOCK_REALTIME, &now);
  decimal made = decimal_of((int64_t)now.tv_sec * 1000000000 + now.tv_nsec);
  if (made.digits) made.power -= 9;
  return made;
}
//// end_Clock
static void end_Clock(head *it) {
  drop(((T_Clock)it)->zone);
  free(it);
}
//// mock_clock
static T_Clock mock_clock(decimal now, T_Zone zone) {
  T_Clock made = make(sizeof *made, end_Clock);
  made->mocked = true;
  made->made_at = mock_now;
  made->start[0] = (uint64_t)(now.digits >> 64), made->start[1] = (uint64_t)now.digits;
  made->start[2] = now.power, made->start[3] = now.minus;
  made->zone = zone;
  return made;
}
