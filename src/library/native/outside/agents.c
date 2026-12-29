//// shape_of_Agents
/* The agents of whoever started this program, or mock ones, which send the lines they
   are given and keep the words of each answer. */
struct Agents { head head; bool mocked; T_List_Text asks, said; int64_t next; int out; };
//// real_agents
static struct Agents real_agents = {.out = -1};
//// end_Agents
static void end_Agents(head *it) {
  drop(((T_Agents)it)->asks);
  drop(((T_Agents)it)->said);
  free(it);
}
//// mock_agents
static T_Agents mock_agents(void) {
  T_Agents made = make(sizeof *made, end_Agents);
  made->mocked = true;
  made->asks = list_room_Text(0);
  made->said = list_room_Text(0);
  made->next = 0;
  made->out = -1;
  return made;
}
//// agents_begin
/* What the program prints from here on goes to standard error, since standard output
   carries the protocol.
   @spec AGENT-032 */
static void agents_begin(T_Agents agents) {
  if (agents->mocked || agents->out >= 0) return;
  fflush(stdout);
  agents->out = dup(1);
  dup2(2, 1);
}
//// agents_end
static void agents_end(T_Agents agents) {
  if (agents->mocked || agents->out < 0) return;
  fflush(stdout);
  dup2(agents->out, 1);
  close(agents->out);
  agents->out = -1;
}
//// agents_next
static T_Option_Text agents_next(T_Agents agents) {
  if (agents->mocked) {
    if (agents->next == agents->asks->count) return (T_Option_Text){0};
    text *line = agents->asks->items[agents->next++];
    keep(line);
    return (T_Option_Text){true, line};
  }
  fflush(stdout);
  text *line = typed_line(&real_terminal, "");
  return line ? (T_Option_Text){true, line} : (T_Option_Text){0};
}
//// agents_say
static void agents_say(T_Agents agents, text *line, text *words) {
  if (agents->mocked) {
    keep(words);
    agents->said = list_add_Text(agents->said, words);
    return;
  }
  line = text_say(text_put(text_room(line->size + 1), line->at, line->size), "\n");
  for (int64_t at = 0; at < line->size;) {
    ssize_t went = write(agents->out, line->at + at, line->size - at);
    if (went < 0 && errno != EINTR) break;
    if (went > 0) at += went;
  }
  drop(line);
}
//// ask_out
/* Runs the program for an agent that sends these lines, and compares the words of each
   answer.
   @spec AGENT-034 */
static void ask_out(int64_t number, T_List_Text calls, T_List_Text written, T_List_Text answers) {
  T_Agents agents = mock_agents();
  keep(calls);
  drop(agents->asks);
  agents->asks = calls;
  keep(agents);
  main_of_asks(agents);
  if (failed) {
    gave_back(number);
    return;
  }
  for (int64_t i = 0; i < calls->count; i++) {
    text *said = i < agents->said->count ? agents->said->items[i] : text_room(0);
    keep(said);
    if (!text_same(said, answers->items[i])) {
      keep(written->items[i]);
      keep(answers->items[i]);
      tell_of(number, "answered", written->items[i], said, answers->items[i]);
      return;
    }
    drop(said);
  }
  drop(agents);
  passed(number);
}
