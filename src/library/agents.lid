
export type Agents native
type Answered<S> {
  now: Option<S>
  json: Text
}
type Offer<S> {
  name: Text
  inputs: List<Text>
  call: fn(now: S, given: Json) -> Option<Answered<S>>
}
type Served {
  name: Text
  about: Text
  tools: Json
}
type AgentAsk = AgentNothing | AgentStart(answer: Text) | AgentReply(answer: Text) | AgentCall(id: Json, name: Text, given: Json, alone: Bool)

error BadInput(why: Text) "{why}"

fn mock_agents() -> Agents native "mock_agents"
fn agents_begin(agents: Agents) native "agents_begin"
fn agents_next(agents: Agents) -> Option<Text> native "agents_next"
fn agents_say(agents: Agents, line: Text, words: Text) native "agents_say"
fn agents_end(agents: Agents) native "agents_end"

fn needed_input<T: Data>(given: Json, tool: Text, name: Text) -> T fails BadInput {
  try may_input(given, name) else fail BadInput("{tool} needs {name}.")
}
fn may_input<T: Data>(given: Json, name: Text) -> Option<T> fails BadInput {
  const part = given.at(name)
  if part == Null { return None }
  match Json.read_part(from: part) {
    value => Some(value)
    BadJson(at, why) => fail BadInput(input_words(name, at, why))
  }
}
fn input_words(name: Text, at: Text, why: Text) -> Text {
  if at == "the top" { return "{name}: {why}" }
  const dot = if at.starts_with("[") { "" } else { "." }
  "{name}{dot}{at}: {why}"
}
fn answer_json<T: Data>(value: T) -> Text { Json.write(value) }
fn as_json<T: Data>(value: T) -> Json { json_read(text: Json.write(value), names: Exact) else Null }
fn asked_line(name: Text, given: Map<Text, Json>) -> Text {
  const about = Fields(["io.modelcontextprotocol/protocolVersion": Words(agent_version), "io.modelcontextprotocol/clientCapabilities": Fields([:])])
  Json.write(Fields(["jsonrpc": Words("2.0"), "id": Number(1), "method": Words("tools/call"), "params": Fields(["_meta": about, "name": Words(name), "arguments": Fields(given)])]))
}

fn offer_act<S, E>(name: Text, inputs: List<Text>, do: fn(now: S, given: Json) -> S fails E) -> Offer<S> {
  Offer(name, inputs, call: fn(now, given) { attempted(what: Doing, do: fn() { Answered(now: Some(try do(now, given)), json: "") }) })
}
fn offer_tell<S, E>(name: Text, inputs: List<Text>, do: fn(now: S, given: Json) -> Text fails E) -> Offer<S> {
  Offer(name, inputs, call: fn(now, given) { attempted(what: Doing, do: fn() { Answered(now: None, json: try do(now, given)) }) })
}
fn no_show<S>() -> fn(S) -> Text { fn(now) { "" } }

const agent_version = "2026-07-28"
const agent_older = ["2025-11-25", "2025-06-18", "2024-11-05"]

fn run_agents<S, F>(agents: Agents, name: Text, about: Text, tools: Text, offers: List<Offer<S>>, start: S, show: fn(S) -> Text, save: fn(S) fails F) {
  const served = Served(name, about, tools: json_read(text: tools, names: Exact) else Null)
  var now = start
  var older = false
  agents_begin(agents)
  while true {
    const line = agents_next(agents) else break
    match agent_heard(line, served, older) {
      AgentNothing => continue
      AgentStart(answer) => {
        older = true
        agents_say(agents, line: answer, words: "")
      }
      AgentReply(answer) => agents_say(agents, line: answer, words: "")
      AgentCall(id, name, given, alone) => {
        const found = offers.find(fn(offer) { offer.name == name })
        if found is None {
          const known = offers.map(fn(offer) { offer.name })
          const words = "There is no tool called {name}, only {listed_words(known)}."
          agents_say(agents, line: agent_refused(id, code: -32602, why: "Unknown tool: {name}", more: Null), words)
        }
        const offer = found else continue
        const wrong = extra_input(given, tool: name, inputs: offer.inputs)
        if wrong is Some(why) {
          agents_say(agents, line: agent_result(id, served, alone, fields: agent_told(words: why, wrong: true)), words: why)
          continue
        }
        const before = now
        const told = offer.call(now: before, given)
        var well = told is Some(_)
        var json = ""
        if told is Some(told) {
          json = told.json
          if told.now is Some(then) {
            const kept = attempted(what: Doing, do: fn() {
              try save(then)
              true
            })
            well = kept is Some(_)
            if well { now = then }
          }
        }
        const after = now
        const words = if not well { attempt_words() else "That did nothing, because of a mistake in the program." } else if told is Some(told) {
          if told.now is Some(_) { show(after) } else { agent_words(json) }
        } else { "" }
        var fields = agent_told(words, wrong: not well)
        if well and alone and json != "" { fields["structuredContent"] = json_read(text: json, names: Exact) else Null }
        agents_say(agents, line: agent_result(id, served, alone, fields), words)
      }
    }
  }
  agents_end(agents)
}

fn agent_words(json: Text) -> Text {
  if json == "" { return "Done." }
  match json_read(text: json, names: Exact) else Null {
    Words(text) => text
    _ => json
  }
}
fn listed_words(names: List<Text>) -> Text {
  const last = names.last() else return "none"
  const others = names.take(names.count - 1).join(", ")
  if names.count == 1 { last } else { "{others} and {last}" }
}
fn extra_input(given: Json, tool: Text, inputs: List<Text>) -> Option<Text> {
  match given {
    Fields(fields) => {
      const extra = fields.keys().find(fn(name) { not inputs.contains(name) }) else return None
      const takes = if inputs.is_empty() { "nothing" } else { listed_words(inputs) }
      Some("{tool} has no input called {extra}. It takes {takes}.")
    }
    Null => None
    _ => Some("The arguments of {tool} are an object, with a field for each input.")
  }
}
fn agent_told(words: Text, wrong: Bool) -> Map<Text, Json> {
  ["content": Items([Fields(["type": Words("text"), "text": Words(words)])]), "isError": Flag(wrong)]
}

fn agent_reply(id: Json, what: Text, said: Json) -> Text {
  var fields: Map<Text, Json> = ["jsonrpc": Words("2.0")]
  if id != Null { fields["id"] = id }
  fields[what] = said
  Json.write(Fields(fields))
}
fn agent_refused(id: Json, code: Int, why: Text, more: Json) -> Text {
  var said: Map<Text, Json> = ["code": Number(code), "message": Words(why)]
  if more != Null { said["data"] = more }
  agent_reply(id, what: "error", said: Fields(said))
}
fn agent_itself(served: Served) -> Json { Fields(["name": Words(served.name), "version": Words("1")]) }
fn agent_result(id: Json, served: Served, alone: Bool, fields: Map<Text, Json>) -> Text {
  if not alone { return agent_reply(id, what: "result", said: Fields(fields)) }
  var all: Map<Text, Json> = ["resultType": Words("complete")]
  all = all.joined(fields)
  all["_meta"] = Fields(["io.modelcontextprotocol/serverInfo": agent_itself(served)])
  agent_reply(id, what: "result", said: Fields(all))
}

fn agent_heard(line: Text, served: Served, older: Bool) -> AgentAsk {
  if line.trimmed() == "" { return AgentNothing }
  const message: Json = json_read(text: line, names: Exact) else return AgentReply(agent_refused(id: Null, code: -32700, why: "This line is not JSON", more: Null))
  const id = message.at("id")
  const known = match id {
    Number(_) => true
    Words(_) => true
    _ => false
  }
  const method = message.at("method")
  const params = message.at("params")
  const fits = match params {
    Null => true
    Fields(_) => true
    _ => false
  }
  if method is Words(method) {
    if fits and id == Null { return AgentNothing }
    if fits and known { return agent_asked(method, id, params, served, older) }
  }
  AgentReply(agent_refused(id: if known { id } else { Null }, code: -32600, why: "This is not a request: it needs a method, an id that is a text or a number, and params that are an object", more: Null))
}
fn agent_asked(method: Text, id: Json, params: Json, served: Served, older: Bool) -> AgentAsk {
  const about = params.at("_meta")
  const version = about.at("io.modelcontextprotocol/protocolVersion")
  const alone = version != Null
  const offers = Fields(["tools": Fields([:])])
  if alone and version != Words(agent_version) {
    return AgentReply(agent_refused(id, code: -32022, why: "Unsupported protocol version", more: Fields(["supported": Items([Words(agent_version)]), "requested": version])))
  }
  if alone and about.at("io.modelcontextprotocol/clientCapabilities") == Null {
    return AgentReply(agent_refused(id, code: -32602, why: "Each request has io.modelcontextprotocol/clientCapabilities in _meta", more: Null))
  }
  if not alone and method == "initialize" {
    const asked = params.at("protocolVersion")
    const version = agent_older.find(fn(known) { asked == Words(known) }) else "2025-11-25"
    return AgentStart(agent_reply(id, what: "result", said: Fields(["protocolVersion": Words(version), "capabilities": offers, "serverInfo": agent_itself(served), "instructions": Words(served.about)])))
  }
  if not alone and not older {
    return AgentReply(agent_refused(id, code: -32602, why: "Each request says its version in _meta, as io.modelcontextprotocol/protocolVersion. This program has {agent_version}, and older ones after initialize", more: Null))
  }
  match method {
    "ping" if not alone => AgentReply(agent_reply(id, what: "result", said: Fields([:])))
    "server/discover" if alone => AgentReply(agent_result(id, served, alone, fields: agent_kept(["supportedVersions": Items([Words(agent_version)]), "capabilities": offers, "instructions": Words(served.about)])))
    "tools/list" if alone => AgentReply(agent_result(id, served, alone, fields: agent_kept(["tools": served.tools])))
    "tools/list" => AgentReply(agent_result(id, served, alone, fields: ["tools": without_shapes(served.tools)]))
    "tools/call" => {
      const name = if params.at("name") is Words(name) { name } else { "" }
      AgentCall(id, name, given: params.at("arguments"), alone)
    }
    _ => AgentReply(agent_refused(id, code: -32601, why: "There is no method {method}", more: Null))
  }
}
fn agent_kept(fields: Map<Text, Json>) -> Map<Text, Json> { fields.joined(["ttlMs": Number(3600000), "cacheScope": Words("public")]) }
fn without_shapes(tools: Json) -> Json {
  if tools is Items(tools) {
    Items(tools.map(fn(tool) {
      match tool {
        Fields(fields) => Fields(fields.remove("outputSchema"))
        _ => tool
      }
    }))
  } else { tools }
}
