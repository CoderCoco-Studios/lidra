goal Pantry "Keep a shopping list that a person's AI app can add to."
  rule once "A thing is on the list once."

app Pantry for Pantry
  state things: List<Text> = []

error AlreadyThere(name: Text) "{name} is on the list already."

action add(name: Text) fails AlreadyThere
  keeps once
{
  if things.contains(name) { fail AlreadyThere(name) }
  things = things.add(name)
}

fn show(pantry: Pantry) -> Text {
  const all = pantry.things.join(", ")
  "On it: {all}"
}

fn main(agents: Agents) {
  agents.run(
    tools: [Tool(do: add, why: "Put a thing on the shopping list.")],
    show,
  )
}

test once: asking [add("Tea"), add("Tea"), add("Milk")] shows [
  "On it: Tea",
  "Tea is on the list already.",
  "On it: Milk, Tea",
]
