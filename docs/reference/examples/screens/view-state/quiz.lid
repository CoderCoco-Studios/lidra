goal Quiz "Ask one question at a time, with its answer hidden until asked for."

app Quiz for Quiz
  state at: Int = 0
  state cards: List<Card> = [
    Card(id: 1, question: "Capital of Norway?", answer: "Oslo"),
    Card(id: 2, question: "Capital of Peru?", answer: "Lima"),
  ]

type Card {
  id: Int
  question: Text
  answer: Text
}

action next() {
  at = if at + 1 < cards.count { at + 1 } else { 0 }
}

view Front(quiz: Quiz) {
  Page(title: "Quiz") {
    if quiz.cards[quiz.at] is Some(card) { Asked(card) keyed card.id }
    Button(label: "Next", press: next())
  }
}

view Asked(card: Card) {
  state shown: Bool = false
  action show() { shown = true }
  Words(card.question)
  if shown {
    Words(card.answer, tone: Strong)
  } else {
    Button(label: "Show the answer", press: show())
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("Show the answer")] shows ["Oslo"]
test doing [Press("Show the answer"), Press("Next")] shows [
  "Capital of Peru?",
  "Show the answer",
]
