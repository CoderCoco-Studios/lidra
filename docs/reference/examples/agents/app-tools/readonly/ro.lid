module Ro "Try something."

fn main(agents: system.Agents) {
  const known = "milk"
  agents.serve(tools: [Tool(do: fn(word: Text) { word == known }, name: "knows", why: "Know.")])
}
