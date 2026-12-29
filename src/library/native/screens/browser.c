//// page_ask
/* Has something done on the page, and waits for its answer. The page is told in lines of
   JSON, as an engine is, and what comes from it starts with an exclamation mark:
   - `!N ok` or `!N no` for call N, and a value or what went wrong
   - `!N at` and what the program's function N is told, with a tab between
   - `!N un` once the page has function N no more
   `browser.js` is the other half.
   @spec WEBJS-030, WEBJS-035, WEBJS-036 */
static T_Option_Text page_ask(far_engine *at, text *library, text *name, text *rest) {
#if defined __wasm__ && !defined LIDRA_ALONE
  CANNOT_WAIT;
#endif
  far_waiting call = {0};
  int64_t visit;
  bool sent = false;
  fflush(stdout);
  pthread_mutex_lock(&at->lock);
  while (!sent && !must_stop() && (visit = page_there())) {
    if (visit < 0) {
      page_nap(at);
      continue;
    }
    if (at->seen != visit) {
      at->seen = visit;
      /* In a web page 1 is the engine beside the page. */
      do at->born = ++far_births;
      while (at->born == 1);
    }
    call.number = ++at->numbers, call.asked = visit, call.next = at->waiting;
    at->waiting = &call;
    char start[64];
    snprintf(start, sizeof start, "{\"call\":%lld,\"born\":%lld,\"lib\":", (long long)call.number, (long long)at->born);
    text *line = json_quote(text_say(text_room(rest->size + 120), start), library);
    line = text_say(text_add(text_say(json_quote(text_say(line, ",\"name\":"), name), ","), rest), "}");
    sent = page_send(line, visit);
    drop(line);
    if (!sent) page_unlink(at, &call);
  }
  while (sent && !call.ended && !must_stop()) page_nap(at);
  if (sent && !call.ended) {
    char line[48];
    snprintf(line, sizeof line, "{\"forget\":%lld}", (long long)call.number);
    page_unlink(at, &call);
    text *words = text_say(text_room(0), line);
    page_send(words, visit);
    drop(words);
  }
  far_lent *gone = at->gone;
  at->gone = 0;
  pthread_mutex_unlock(&at->lock);
  for (far_lent *next; gone; gone = next) next = gone->next, drop(gone->run), drop(gone->hears), free(gone);
  if (must_stop()) {
    if (call.answer) drop(call.answer);
    stop_here();
  }
  if (far_lost.why) drop(far_lost.why), far_lost.why = 0;
  if (!sent) return page_none(library);
  if (call.answer && !call.failed) return (T_Option_Text){true, call.answer};
  drop(far_failure);
  if (!(far_failure = call.answer)) page_failed(text_add(text_say(text_add(text_say(text_room(120), "the page was closed or loaded again while "), library), " ran "), name));
  return (T_Option_Text){0};
}
//// page_none
/* What a call gives where no browser draws the screen.
   @spec WEBJS-035 */
static T_Option_Text page_none(text *library) {
  drop(far_failure);
  page_failed(text_say(text_add(text_room(120), library), " runs on the page, and no browser draws this program's Screen"));
  return (T_Option_Text){0};
}
//// page_failed
static void page_failed(text *said) { far_failure = text_say(json_quoted(text_say(text_room(160), "{\"name\":\"\",\"code\":\"\",\"trace\":\"\",\"about\":\"\",\"kinds\":\"\",\"said\":"), said), "}"); }
//// page_nap
/* Waits for news of the page, and looks now and then whether to stop. The lock is held. */
static void page_nap(far_engine *at) {
  struct timespec until;
  clock_gettime(CLOCK_REALTIME, &until);
  until.tv_nsec += 20000000;
  if (until.tv_nsec >= 1000000000) until.tv_nsec -= 1000000000, until.tv_sec++;
  pthread_cond_timedwait(&at->news, &at->lock, &until);
}
//// page_unlink
static void page_unlink(far_engine *at, far_waiting *call) {
  for (far_waiting **it = &at->waiting; *it; it = &(*it)->next)
    if (*it == call) {
      *it = call->next;
      return;
    }
}
//// page_drop
/* Tells the page that nobody holds this any more.
   @spec WEBJS-032 */
static void page_drop(far_engine *at, T_Held held) {
  pthread_mutex_lock(&at->lock);
  if (at->born == held->born) {
    char start[48];
    snprintf(start, sizeof start, "{\"drop\":%lld,\"free\":", (long long)held->number);
    text *line = text_say(json_quote(text_say(text_room(64), start), held->freed), "}");
    page_send(line, at->seen);
    drop(line);
  }
  pthread_mutex_unlock(&at->lock);
}
//// page_told
/* Takes what comes from the page if it is about calls, or that this visit of it is over,
   where it is nothing. Gives whether it was. */
static bool page_told(far_engine *at, text *report, int64_t visit) {
  if (!report) {
    pthread_mutex_lock(&at->lock);
    for (far_waiting **it = &at->waiting; *it;) {
      far_waiting *one = *it;
      if (one->asked == visit) *it = one->next, one->ended = true;
      else it = &one->next;
    }
    pthread_cond_broadcast(&at->news);
    pthread_mutex_unlock(&at->lock);
    return true;
  }
  if (!report->size || report->at[0] != '!') return false;
  report = text_put(report, "", 1);
  char *rest;
  int64_t number = strtoll(report->at + 1, &rest, 10), size = report->at + report->size - 1 - rest;
  char what = size > 2 ? rest[1] : 0;
  text *more = size > 4 ? text_of(rest + 4, size - 4) : text_room(0);
  listener *hears = 0;
  pthread_mutex_lock(&at->lock);
  if (what == 'u' || what == 'a') {
    for (far_lent **it = &at->lent; *it; it = &(*it)->next) {
      if ((*it)->number != number) continue;
      if (what == 'u') far_let_go(at, it);
      else keep(hears = page_listener(*it));
      break;
    }
  } else {
    for (far_waiting **it = &at->waiting; *it; it = &(*it)->next) {
      if ((*it)->number != number) continue;
      far_waiting *one = *it;
      *it = one->next;
      one->failed = what != 'o', one->answer = more, one->ended = true;
      more = 0;
      break;
    }
  }
  pthread_cond_broadcast(&at->news);
  pthread_mutex_unlock(&at->lock);
  if (hears) listener_told(hears, more);
  else drop(more);
  drop(report);
  return true;
}
//// listener
/* A function of the program that is told what happens on the page: which job gave it, and
   what it has not been told yet. It is told of one thing at a time, as a part of that job,
   for as long as the screen wants the job.
   @spec WEBJS-033 */
typedef struct happened { text *given; struct happened *next; } happened;
typedef struct listener { closure base; closure *run; int64_t job; struct block *of; bool runs; happened *first, *last; } listener;
//// end_listener
static void end_listener(head *what) {
  listener *it = (listener *)what;
  for (happened *one = it->first, *next; one; one = next) next = one->next, drop(one->given), free(one);
  drop(it->run);
  free(it);
}
//// page_listener
static listener *page_listener(far_lent *of) {
  if (of->hears) return of->hears;
  listener *made = make(sizeof *made, end_listener);
  *made = (listener){.base = {.head = made->base.head, .code = (void (*)(void))listener_runs}, .run = of->run, .job = of->job, .of = of->block};
  /* Several threads hold it. */
  made->base.head.count = -1;
  keep(of->run);
  return of->hears = made;
}
//// listener_told
static void listener_told(listener *it, text *given) {
  happened *one = room_for(0, sizeof *one, 1, 0);
  *one = (happened){given};
  pthread_mutex_lock(&turns);
  T_Crew crew = page_crew();
  bool wanted = crew && (!it->job || (it->of == &crew->jobs && crew_wants(crew, it->job))), starts = wanted && !it->runs;
  if (wanted) {
    if (it->last) it->last->next = one;
    else it->first = one;
    it->last = one;
  }
  if (starts) it->runs = true, crew_start(crew, 0, &it->base, it->job);
  pthread_mutex_unlock(&turns);
  if (!wanted) drop(given), free(one);
  if (!starts) drop(it);
}
//// listener_runs
static void listener_runs(closure *self, int64_t number) {
  (void)number;
  listener *it = (listener *)self;
  for (;;) {
    pthread_mutex_lock(&turns);
    happened *one = it->first;
    if (!one) it->runs = false;
    else if (!(it->first = one->next)) it->last = 0;
    pthread_mutex_unlock(&turns);
    if (!one) return;
    text *given = one->given;
    free(one);
    text *made = ((text *(*)(closure *, text *))it->run->code)(it->run, given);
    if (made) drop(made);
    if (!failed) continue;
    error *why = failed;
    failed = 0;
    text *said = why->kind->words(why);
    fflush(stdout);
    fprintf(stderr, "A function given to the page failed: %.*s\n", (int)said->size, said->at);
    drop(said);
    drop(why);
  }
}
//// crew_wants
/* Whether the screen still wants this job. The lock is held. */
static bool crew_wants(T_Crew crew, int64_t number) {
  if (number > crew->since) return true;
  for (int64_t i = 0; crew->wanted && i < crew->wanted->count; i++)
    if (crew->wanted->items[i] == number) return true;
  return false;
}
