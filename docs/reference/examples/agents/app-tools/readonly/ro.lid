goal Ro "Try something."

module Ro for Ro

fn main(agents: Agents) {
  const known = "milk"
  agents.serve(tools: [Tool(do: fn(word: Text) { word == known }, name: "knows", why: "Know.")])
}
