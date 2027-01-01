app Helper on terminal, page "Ask a helper questions without leaving the terminal."
  rule needs_words "A question with no words is not sent."
  rule keeps_part "Stopping an answer keeps the part that has come."
  choice one_answer "A new question ends the answer before it. Several answers at once lost: they would be mixed up on the screen."
  state turns: List<Turn> = []
  state answering: Option<Int> = None

type Turn {
  id: Int
  question: Text
  answer: Text
}

type Job = Answer(id: Int, question: Text)

error NoWords "Type a question first."

const address = "wss://helper.example.com/ask"

action ask(question: Text) fails NoWords
  keeps needs_words, one_answer
{
  if question.words().is_empty() { fail NoWords }
  const id = turns.count + 1
  turns = turns.add(Turn(id, question, answer: ""))
  answering = Some(id)
}

action heard(part: Text) {
  const last = turns.count - 1
  const turn = turns[last] else return
  turns[last] = turn.copy(answer: "{turn.answer}{part}")
}

action stop()
  keeps keeps_part
{
  answering = None
}

action cut_off(why: Text) {
  const last = turns.count - 1
  const turn = turns[last] else return
  turns[last] = turn.copy(answer: "{turn.answer} (No more came: {why})")
  answering = None
}

fn jobs(helper: Helper) -> List<Job> {
  helper.turns.filter(fn(turn) { helper.answering == Some(turn.id) })
    .map(fn(turn) { Answer(id: turn.id, question: turn.question) })
}

fn work(job: Job, net: system.Network, tell: fn(Action)) -> Action {
  match job {
    Answer(question) => {
      match listen(question, net, tell) {
        NetworkError as problem => { return cut_off(problem.message) }
      }
      stop()
    }
  }
}

fn listen(question: Text, net: system.Network, tell: fn(Action))
  fails NetworkError
{
  try with line = net.connect(address) {
    try line.send(question)
    for part in try line.messages() { tell(heard(part)) }
  }
}

view Front(helper: Helper) {
  Page(title: "Helper") {
    Column(gap: Medium) {
      Feed(label: "Conversation", look: [Share(1)]) {
        for turn in helper.turns keyed turn.id { Said(turn) }
      }
      if helper.answering is Some {
        Progress(label: "Answering")
        Shortcut(label: "Stop", keys: [Escape], press: stop())
      }
      AskBar(send: ask)
    }
  }
}

view Said(turn: Turn) {
  Words("> {turn.question}", tone: Quiet)
  Words(turn.answer)
}

view AskBar(send: fn(Text) -> Action) {
  state draft: Text = ""
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const sent = send(draft)
    draft = ""
    sent
  }
  Row(gap: Small, align: Middle) {
    Field(
      label: "Your question",
      text: draft,
      change: Some(typed),
      enter: Some(submit()),
      lines: 6,
      look: [Share(1)],
    )
    Button(
      label: "Ask",
      press: submit(),
      tone: Strong,
      look: [InTerminal([Hidden])],
    )
  }
}

fn main(screen: system.Screen, net: system.Network) {
  const helper = net.only("helper.example.com")
  screen.run(
    Front,
    jobs,
    work: fn(job, tell) { work(job, net: helper, tell) },
  )
}

test needs_words: doing [
  Enter("Your question"),
] shows ["Type a question first."]
test keeps_part: after [
  ask("Why is the sky blue?"),
  heard("Blue light"),
  stop(),
] turns.any(fn(turn) { turn.answer == "Blue light" })
test one_answer {
  const both = Helper().after(ask("One")).after(ask("Two"))
  jobs(both) == [Answer(id: 2, question: "Two")]
}
