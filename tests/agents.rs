//! What agents reach through the Model Context Protocol: docs/intent/agents.

mod common;
use common::*;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Stdio};

const META: &str = r#""_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}"#;

/// Someone who speaks the protocol to a program.
struct Client {
    child: Child,
    to: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
    next: u32,
}

impl Client {
    fn of(command: &mut std::process::Command) -> Client {
        let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let (to, from) = (child.stdin.take(), BufReader::new(child.stdout.take().unwrap()));
        Client { child, to, from, next: 0 }
    }

    fn tool(folder: &Folder) -> Client {
        Client::of(folder.command().arg("mcp"))
    }

    fn say(&mut self, line: &str) {
        writeln!(self.to.as_mut().unwrap(), "{line}").unwrap();
    }

    fn hear(&mut self) -> String {
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        line.trim_end().to_string()
    }

    /// Sends a request with what follows its `_meta`, and gives the answer to it.
    fn ask(&mut self, method: &str, more: &str) -> String {
        self.next += 1;
        let id = self.next;
        self.say(&format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{{{META}{more}}}}}"#));
        let answer = self.hear();
        assert!(answer.starts_with(&format!(r#"{{"jsonrpc":"2.0","id":{id},"#)), "{answer}");
        answer
    }

    fn call(&mut self, tool: &str, values: &str) -> String {
        self.ask("tools/call", &format!(r#","name":"{tool}","arguments":{{{values}}}"#))
    }

    /// Ends the input, and gives the exit code and anything not yet heard.
    fn end(mut self) -> (i32, String) {
        self.to = None;
        let mut rest = String::new();
        std::io::Read::read_to_string(&mut self.from, &mut rest).unwrap();
        (self.child.wait().unwrap().code().unwrap_or(-1), rest)
    }
}

fn holds_all(answer: &str, parts: &[&str]) {
    for part in parts {
        assert!(answer.contains(part), "{part}\nin {answer}");
    }
}

// The tool

const FAILS: &str = "module Bad \"Try something.\"\n\nfn a() -> Int { b }\n";
const TALKS: &str = "module Talk \"Try something.\"\n\nfn main(terminal: system.Terminal, settings: system.Settings) {\n  for line in terminal.lines() { terminal.print(\"heard {line}\") }\n  for word in settings.words { terminal.print(\"word {word}\") }\n  terminal.complain(\"done\")\n}\n";

// @spec AGENT-001, AGENT-002, AGENT-008, AGENT-040
#[test]
fn the_tool_says_what_it_offers() {
    let folder = Folder::new();
    let mut client = Client::tool(&folder);
    let found = client.ask("server/discover", "");
    holds_all(&found, &[r#""resultType":"complete""#, r#""supportedVersions":["2026-07-28"]"#, r#""capabilities":{"tools":{}}"#, r#""io.modelcontextprotocol/serverInfo":{"name":"lidra""#, r#""instructions":"Lidra is a small typed language where the reason for the code is part of the code."#, r#""ttlMs":"#, r#""cacheScope":"public""#]);
    let list = client.ask("tools/list", "");
    let places: Vec<usize> = ["guide", "intent", "check", "test", "run"].iter().map(|name| list.find(&format!(r#"{{"name":"{name}","#)).unwrap_or_else(|| panic!("{name} in {list}"))).collect();
    assert!(places.is_sorted(), "{list}");
    holds_all(&list, &[r#""resultType":"complete""#, r#""inputSchema":{"type":"object","properties":{"word":{"type":"string""#, r#""required":["file"]"#]);
    let tools: Vec<&str> = places.iter().zip(places[1..].iter().chain([&list.len()])).map(|(from, to)| &list[*from..*to]).collect();
    let reads = |tool: &str| tool.contains(r#""readOnlyHint":true"#);
    assert_eq!(tools.iter().map(|tool| reads(tool)).collect::<Vec<_>>(), [true, true, false, false, false]);
    assert_eq!(list, client.ask("tools/list", "").replace(r#""id":3"#, r#""id":2"#));
    assert_eq!(client.end(), (0, String::new()));
}

// @spec AGENT-003, AGENT-004
#[test]
fn the_tool_gives_what_its_commands_print() {
    let folder = Folder::with("bad.lid", FAILS);
    folder.write("hello.lid", HELLO);
    // What a command says of tests differs once they are known to pass.
    folder.lidra(&["test", "hello.lid"]);
    let mut client = Client::tool(&folder);
    let guide = client.call("guide", r#""word":"Queue""#);
    holds_all(&guide, &["Queue(limit: 10) makes one", r#""isError":false"#]);
    holds_all(&client.call("guide", ""), &["# Lidra in one page"]);
    holds_all(&client.call("guide", r#""word":"Quee""#), &["Lidra has nothing called Quee", r#""isError":true"#]);
    let printed = |word: &str| folder.lidra(&[word, "hello.lid"]).out.trim_end().replace('"', "\\\"").replace('\n', "\\n");
    for word in ["check", "test", "intent"] {
        holds_all(&client.call(word, r#""file":"hello.lid""#), &[&printed(word), r#""isError":false"#]);
    }
    for word in ["check", "test", "run"] {
        holds_all(&client.call(word, r#""file":"bad.lid""#), &["bad.lid:3:17: nothing here is called b", r#""isError":true"#]);
    }
    holds_all(&client.call("check", ""), &["check needs file", r#""isError":true"#]);
    holds_all(&client.call("check", r#""file":7"#), &["file is a text", r#""isError":true"#]);
    holds_all(&client.call("check", r#""file":"hello.lid","fiel":1"#), &["check has no input called fiel", r#""isError":true"#]);
    assert_eq!(client.end().0, 0);
}

// @spec AGENT-005, AGENT-006
#[test]
fn the_tool_runs_a_program() {
    let folder = Folder::with("talk.lid", TALKS);
    folder.write("forever.lid", "module Forever \"Try something.\"\n\nfn main(terminal: system.Terminal) {\n  terminal.print(\"started\")\n  var n = 0\n  while true { n = 1 - n }\n}\n");
    folder.write("fails.lid", "module Fails \"Try something.\"\n\nerror Broken \"It broke.\"\n\nfn run(terminal: system.Terminal) fails Broken {\n  terminal.print(\"before\")\n  fail Broken\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    Broken as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    let mut client = Client::tool(&folder);
    let ran = client.call("run", r#""file":"talk.lid","words":["x y","--z"],"input":"one\ntwo\n""#);
    holds_all(&ran, &[r#"{"type":"text","text":"heard one\nheard two\nword x y\nword --z"}"#, r#""Standard error:\ndone""#, r#""Exit code 0""#, r#""isError":false"#]);
    let ran = client.call("run", r#""file":"fails.lid""#);
    holds_all(&ran, &[r#""before""#, "It broke.", r#""Exit code 1""#, r#""isError":true"#]);
    let start = std::time::Instant::now();
    let ran = client.call("run", r#""file":"forever.lid","limit":0.5"#);
    holds_all(&ran, &[r#""started""#, "It was still running after 0.5 seconds, so it was stopped.", r#""isError":true"#]);
    assert!(start.elapsed().as_secs() < 20);
    assert_eq!(client.end().0, 0);
}

// @spec AGENT-007
#[cfg(unix)]
#[test]
fn files_outside_the_folder_are_refused() {
    let outside = Folder::with("hello.lid", HELLO);
    let folder = Folder::with("hello.lid", HELLO);
    std::os::unix::fs::symlink(outside.0.join("hello.lid"), folder.0.join("link.lid")).unwrap();
    std::fs::create_dir(folder.0.join("inner")).unwrap();
    folder.write("inner/hello.lid", HELLO);
    let away = format!("../{}/hello.lid", outside.0.file_name().unwrap().to_str().unwrap());
    let whole = outside.0.join("hello.lid").display().to_string();
    let own = folder.0.join("hello.lid").display().to_string();
    let mut client = Client::tool(&folder);
    for file in [&away, &whole, "link.lid", "../nothing/hello.lid", "/etc/passwd"] {
        for tool in ["check", "test", "intent", "run"] {
            holds_all(&client.call(tool, &format!(r#""file":"{file}""#)), &["is outside the folder", r#""isError":true"#]);
        }
    }
    for file in ["inner/hello.lid", "inner/../hello.lid", &own] {
        holds_all(&client.call("check", &format!(r#""file":"{file}""#)), &["OK", r#""isError":false"#]);
    }
    holds_all(&client.call("check", r#""file":"none.lid""#), &["There is no file called", r#""isError":true"#]);
    holds_all(&client.call("check", r#""file":"--all.lid""#), &["There is no file called", r#""isError":true"#]);
    client.end();
}

// The protocol

// @spec AGENT-040, AGENT-042
#[test]
fn what_is_wrong_is_answered_and_the_next_request_works() {
    let folder = Folder::new();
    let mut client = Client::tool(&folder);
    let mut wrong = |line: &str, parts: &[&str]| {
        client.say(line);
        holds_all(&client.hear(), parts);
    };
    wrong("{\"jsonrpc\":", &[r#""code":-32700"#]);
    wrong("[]", &[r#""code":-32600"#]);
    wrong(r#"{"jsonrpc":"2.0","id":"a"}"#, &[r#""id":"a""#, r#""code":-32600"#]);
    wrong(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#, &[r#""id":1"#, r#""code":-32602"#]);
    wrong(&format!(r#"{{"jsonrpc":"2.0","id":2,"method":"resources/list","params":{{{META}}}}}"#), &[r#""code":-32601"#, "resources/list"]);
    wrong(&format!(r#"{{"jsonrpc":"2.0","id":"\u00e9\ud83d\ude00\n","method":"tools/call","params":{{{META},"name":"cook"}}}}"#), &["\"id\":\"é😀\\n\"", r#""code":-32602"#, "Unknown tool: cook"]);
    let other = META.replace("2026-07-28", "1900-01-01");
    wrong(&format!(r#"{{"jsonrpc":"2.0","id":3,"method":"tools/list","params":{{{other}}}}}"#), &[r#""code":-32022"#, r#""data":{"supported":["2026-07-28"],"requested":"1900-01-01"}"#]);
    // A notification has no answer.
    client.say(r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":9}}"#);
    client.say("");
    holds_all(&client.ask("tools/list", ""), &[r#""tools":["#]);
    client.end();
}

// @spec AGENT-041
#[test]
fn the_older_start_works() {
    let folder = Folder::new();
    let start = |version: &str| format!(r#"{{"jsonrpc":"2.0","id":0,"method":"initialize","params":{{"protocolVersion":"{version}","capabilities":{{}},"clientInfo":{{"name":"x","version":"1"}}}}}}"#);
    for (asked, given) in [("2025-06-18", "2025-06-18"), ("2025-11-25", "2025-11-25"), ("2030-01-01", "2025-11-25")] {
        let mut client = Client::tool(&folder);
        client.say(&start(asked));
        holds_all(&client.hear(), &[&format!(r#""protocolVersion":"{given}""#), r#""capabilities":{"tools":{}}"#, r#""serverInfo":{"name":"lidra""#, r#""instructions":"#]);
        client.say(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
        client.say(r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#);
        assert_eq!(client.hear(), r#"{"jsonrpc":"2.0","id":1,"result":{}}"#);
        client.say(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"guide","arguments":{"word":"Queue"}}}"#);
        let answer = client.hear();
        holds_all(&answer, &["Queue(limit: 10)", r#""isError":false"#]);
        assert!(!answer.contains("resultType"), "{answer}");
        client.end();
    }
}

// @spec AGENT-009
#[test]
fn a_call_can_be_cancelled() {
    let folder = Folder::with("forever.lid", "module Forever \"Try something.\"\n\nfn main() {\n  var n = 0\n  while true { n = 1 - n }\n}\n");
    let mut client = Client::tool(&folder);
    client.say(&format!(r#"{{"jsonrpc":"2.0","id":"long","method":"tools/call","params":{{{META},"name":"run","arguments":{{"file":"forever.lid"}}}}}}"#));
    // Another request is answered meanwhile.
    holds_all(&client.ask("tools/list", ""), &[r#""tools":["#]);
    std::thread::sleep(std::time::Duration::from_millis(500));
    client.say(r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":"long"}}"#);
    let start = std::time::Instant::now();
    holds_all(&client.call("guide", r#""word":"Queue""#), &["Queue(limit: 10)"]);
    assert_eq!(client.end(), (0, String::new()));
    assert!(start.elapsed().as_secs() < 15);
}

// A program's own tools

const SHOPPING: &str = r#"app Shopping "Keep a list that an agent can help with."
  rule once "The same thing is on the list once."
  state things: List<Thing> = []

type Name: Text "What a thing is called."
  rule short "A name has 1 to 10 letters." { value.characters.count >= 1 and value.characters.count <= 10 }

type Thing {
  name: Name
  count: Int
  kind: Kind
}

type Kind = Food | Other(shop: Text)

error AlreadyThere(name: Name) "{name.value} is on the list already."
error Full "There is no room to save."

action add(name: Name, count: Int = 1, kind: Kind = Food, by: Option<Date> = None) fails AlreadyThere
  keeps once
{
  if things.any(fn(thing) { thing.name == name }) { fail AlreadyThere(name) }
  const more = if by is Some(_) { 1 } else { 0 }
  things = things.add(Thing(name, count: count + more, kind))
}

action clear() { things = [] }

fn at_least(shopping: Shopping, count: Int) -> List<Thing> {
  shopping.things.filter(fn(thing) { thing.count >= count })
}

fn double(number: Int) -> Int { number * 2 }

fn unlucky(number: Int) -> Int {
  const all = [1, 2, 3]
  all[number] else bug "it was {number}"
}

fn show(shopping: Shopping) -> Text {
  const each = shopping.things.map(fn(thing) { "{thing.count} {thing.name.value}" })
  const all = each.join(", ")
  "On it: {all}"
}

fn main(agents: system.Agents, terminal: system.Terminal) {
  agents.run(
    tools: [
      Tool(do: add, why: "Put a thing on the list."),
      Tool(do: at_least, why: "Read what is needed most."),
      Tool(do: double, why: "Double a number."),
      Tool(do: unlucky, why: "Count on luck."),
      Tool(
        do: fn(word: Text) { terminal.print("said {word}") },
        name: "say",
        why: "Say a word.",
      ),
    ],
    show,
    save: fn(shopping) { if shopping.things.count > 2 { fail Full } },
  )
}
"#;

fn shopping(tests: &str) -> Folder {
    let folder = Folder::with("shopping.lid", format!("{SHOPPING}\n{tests}"));
    let ran = folder.lidra(&["check", "shopping.lid"]);
    assert_eq!((ran.code, ran.err.lines().filter(|line| !line.contains("warning")).collect::<String>().as_str()), (0, ""), "{}", ran.err);
    folder
}

const ONCE: &str = "test once: after [add(Name(\"Tea\"))] things.count == 1\n";

// @spec AGENT-020, AGENT-021, AGENT-022, AGENT-024, AGENT-030, AGENT-031, AGENT-035, AGENT-040
#[test]
fn a_program_says_what_it_offers() {
    let folder = shopping(ONCE);
    let mut client = Client::of(folder.command().args(["run", "shopping.lid"]));
    let found = client.ask("server/discover", "");
    holds_all(&found, &[r#""resultType":"complete""#, r#""supportedVersions":["2026-07-28"]"#, r#""capabilities":{"tools":{}}"#, r#""name":"Shopping""#, r#""instructions":"Keep a list that an agent can help with.""#, r#""ttlMs":"#, r#""cacheScope":"#]);
    let list = client.ask("tools/list", "");
    let places: Vec<usize> = ["add", "at_least", "double", "unlucky", "say"].iter().map(|name| list.find(&format!(r#"{{"name":"{name}","#)).unwrap_or_else(|| panic!("{name} in {list}"))).collect();
    assert!(places.is_sorted() && !list.contains("clear"), "{list}");
    let tools: Vec<&str> = places.iter().zip(places[1..].iter().chain([&list.len()])).map(|(from, to)| &list[*from..*to]).collect();
    holds_all(
        tools[0],
        &[
            r#""description":"Put a thing on the list. The same thing is on the list once. A name has 1 to 10 letters.""#,
            r#""inputSchema":{"type":"object","properties":{"name":{"type":"string","description":"A name has 1 to 10 letters."},"count":{"type":"integer""#,
            r#""kind":{"anyOf":[{"const":"Food"},{"type":"object","properties":{"Other":{"type":"object","properties":{"shop":{"type":"string"}},"required":["shop"]"#,
            r#""by":{"type":"string","format":"date"}"#,
            r#""required":["name"],"additionalProperties":false}"#,
        ],
    );
    assert!(!tools[0].contains("outputSchema"), "{list}");
    holds_all(tools[1], &[r#""properties":{"count":{"type":"integer""#, r#""outputSchema":{"type":"array","items":{"type":"object","properties":{"name":"#]);
    holds_all(tools[2], &[r#""outputSchema":{"type":"integer""#]);
    let reads: Vec<bool> = tools.iter().map(|tool| tool.contains(r#""annotations":{"readOnlyHint":true}"#)).collect();
    assert_eq!(reads, [false, true, true, true, false]);
    assert_eq!(client.end(), (0, String::new()));
}

// @spec AGENT-025, AGENT-026, AGENT-028, AGENT-029, AGENT-030, AGENT-032
#[test]
fn a_program_does_what_an_agent_asks() {
    let folder = shopping(ONCE);
    let mut client = Client::of(folder.command().args(["run", "shopping.lid"]));
    holds_all(&client.call("add", r#""name":"Tea""#), &[r#""content":[{"type":"text","text":"On it: 1 Tea"}]"#, r#""isError":false"#]);
    holds_all(&client.call("add", r#""name":"Tea""#), &[r#""text":"Tea is on the list already.""#, r#""isError":true"#]);
    holds_all(&client.call("add", r#""name":"Nails","count":4,"kind":{"Other":{"shop":"Bo's"}},"by":"2027-01-05""#), &[r#""text":"On it: 1 Tea, 5 Nails""#]);
    // It could not be saved, so it is not there.
    holds_all(&client.call("add", r#""name":"Jam""#), &[r#""text":"There is no room to save.""#, r#""isError":true"#]);
    let listed = client.call("at_least", r#""count":2"#);
    let nails = r#"[{"name":"Nails","count":5,"kind":{"Other":{"shop":"Bo's"}}}]"#;
    holds_all(&listed, &[&format!(r#""structuredContent":{nails}"#), &format!(r#""text":"{}""#, nails.replace('"', "\\\""))]);
    holds_all(&client.call("double", r#""number":21"#), &[r#""text":"42""#, r#""structuredContent":42"#]);
    holds_all(&client.call("say", r#""word":"hello""#), &[r#""text":"Done.""#, r#""isError":false"#]);
    holds_all(&client.call("unlucky", r#""number":1"#), &[r#""structuredContent":2"#]);
    holds_all(&client.call("unlucky", r#""number":7"#), &["mistake in the program", r#""isError":true"#]);
    holds_all(&client.call("at_least", r#""count":5"#), &[r#""name":"Nails""#]);
    let mut complained = String::new();
    client.to = None;
    std::io::Read::read_to_string(client.child.stderr.as_mut().unwrap(), &mut complained).unwrap();
    holds_all(&complained, &["said hello\n", "it was 7"]);
    assert_eq!(client.end(), (0, String::new()));
}

// @spec AGENT-021, AGENT-027
#[test]
fn a_call_that_does_not_fit_is_not_made() {
    let folder = shopping(ONCE);
    let mut client = Client::of(folder.command().args(["run", "shopping.lid"]));
    for (tool, values, why) in [
        ("add", "", "add needs name"),
        ("add", r#""name":5"#, "name: "),
        ("add", r#""name":"Marmalade and jam""#, "name: A name has 1 to 10 letters."),
        ("add", r#""name":"Tea","kind":{"Other":{}}"#, "kind.Other.shop: "),
        ("add", r#""name":"Tea","amount":2"#, "add has no input called amount. It takes name, count, kind and by."),
    ] {
        let answer = client.call(tool, values);
        holds_all(&answer, &[why, r#""isError":true"#]);
    }
    holds_all(&client.call("clear", ""), &[r#""error":{"code":-32602,"message":"Unknown tool: clear""#]);
    holds_all(&client.call("add", r#""name":"Tea","count":null"#), &["On it: 1 Tea\""]);
    client.end();
}

// @spec AGENT-040, AGENT-041, AGENT-042
#[test]
fn a_program_speaks_both_kinds_of_the_protocol() {
    let folder = shopping(ONCE);
    let mut client = Client::of(folder.command().args(["run", "shopping.lid"]));
    client.say("nonsense");
    holds_all(&client.hear(), &[r#""code":-32700"#]);
    client.say("[]");
    holds_all(&client.hear(), &[r#""code":-32600"#]);
    client.say(r#"{"jsonrpc":"2.0","id":7,"method":"tools/list"}"#);
    holds_all(&client.hear(), &[r#""id":7"#, r#""code":-32602"#, "2026-07-28"]);
    client.say(r#"{"jsonrpc":"2.0","id":7,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"1999-01-01","io.modelcontextprotocol/clientCapabilities":{}}}}"#);
    holds_all(&client.hear(), &[r#""code":-32022"#, r#""supported":["2026-07-28"]"#, r#""requested":"1999-01-01""#]);
    holds_all(&client.ask("prompts/list", ""), &[r#""code":-32601"#]);
    client.say(r#"{"jsonrpc":"2.0","id":"a","method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"x","version":"1"}}}"#);
    holds_all(&client.hear(), &[r#""id":"a""#, r#""protocolVersion":"2025-06-18""#, r#""serverInfo":{"name":"Shopping""#]);
    client.say(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    client.say(r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#);
    assert_eq!(client.hear(), r#"{"jsonrpc":"2.0","id":1,"result":{}}"#);
    client.say(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#);
    let list = client.hear();
    // The older versions had shapes only for results that are objects.
    assert!(list.contains(r#""name":"double""#) && !list.contains("outputSchema") && !list.contains("resultType"), "{list}");
    client.say(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"double","arguments":{"number":4}}}"#);
    let answer = client.hear();
    assert!(answer.contains(r#""text":"8""#) && !answer.contains("structuredContent"), "{answer}");
    client.end();
}

// @spec AGENT-020, AGENT-030
#[test]
fn a_program_without_an_app_offers_tools() {
    let code = "module Notes \"Find things.\"\n\ntype Tree { name: Text  under: List<Tree> }\n\nfn grown(name: Text, extra: Json) -> Tree { Tree(name, under: [Tree(name: Json.write(extra), under: [])]) }\n\nfn main(agents: system.Agents) {\n  const known = \"milk\"\n  agents.serve(tools: [\n    Tool(do: grown, why: \"Grow.\"),\n    Tool(do: fn(word: Text) { word == known }, name: \"knows\", why: \"Look a word up.\"),\n  ])\n}\n";
    let folder = Folder::with("notes.lid", code.replace("name: Text  under", "name: Text\n  under"));
    let mut client = Client::of(folder.command().args(["run", "notes.lid"]));
    holds_all(&client.ask("tools/list", ""), &[r##""outputSchema":{"$ref":"#/$defs/Tree","$defs":{"Tree":{"type":"object""##, r#""extra":{}"#]);
    holds_all(&client.call("grown", r#""name":"a","extra":[1,null]"#), &[r#""structuredContent":{"name":"a","under":[{"name":"[1,null]","under":[]}]}"#]);
    holds_all(&client.call("knows", r#""word":"milk""#), &[r#""structuredContent":true"#]);
    assert_eq!(client.end(), (0, String::new()));
}

// @spec AGENT-023, AGENT-033
#[test]
fn tools_are_checked() {
    let wrong = |list: &str, line: &str| {
        let code = format!("{}\nfn main(agents: system.Agents, files: system.Files) {{\n  files.inside(\".\")\n  agents.run(tools: [{list}], show)\n}}\n", SHOPPING.split("\nfn main").next().unwrap());
        let found = whole_file_problems(&code);
        assert!(found.contains(line), "no {line:?} in:\n{found}");
    };
    wrong("Tool(do: fn(n: Int) { n }, why: \"Try.\")", "a tool made on the spot needs a name, such as name: \"search\"");
    wrong("Tool(do: double, why: \"Try.\"), Tool(do: unlucky, name: \"double\", why: \"Try.\")", "two tools are called double");
    wrong("Tool(do: fn(n: Int) { n }, name: \"to do\", why: \"Try.\")", "a tool's name has only letters, digits, _, - and .");
    wrong("Tool(do: fn(at: system.Files) { Some(at) is Some(_) }, name: \"look\", why: \"Try.\")", "an agent sends and gets only data, and a system.Files is not data. Look at at");
    wrong("Tool(do: fn(_: Int) { files }, name: \"look\", why: \"Try.\")", "an agent sends and gets only data, and a system.Files is not data. Look at what look gives");
    wrong("Tool(do: double)", "Tool needs");
    wrong("Tool(do: 5, why: \"Try.\")", "Tool needs a function");
    wrong("double", "tools lists each one as Tool(do: ..., why: \"...\")");
    let code = format!("{TOP}fn a(n: Int) -> Int {{ n }}\nfn main(agents: system.Agents) {{ agents.run(tools: [Tool(do: a, why: \"Try.\")], show: fn(x: Int) {{ \"\" }}) }}\n");
    assert!(whole_file_problems(&code).contains("run needs an app, and this file has a module"), "{}", whole_file_problems(&code));
}

// @spec AGENT-034
#[test]
fn a_test_asks_as_an_agent_would() {
    shopping(&format!(
        "{ONCE}
test asking [
  add(\"Tea\"),
  add(\"Tea\"),
  add(name: \"Nails\", kind: Other(\"Bo's\")),
  add(),
  add(\"Marmalade and jam\"),
  double(4),
  at_least(9),
  say(\"hello\"),
  clear(),
] shows [
  \"On it: 1 Tea\",
  \"Tea is on the list already.\",
  \"On it: 1 Tea, 1 Nails\",
  \"add needs name.\",
  \"name: A name has 1 to 10 letters.\",
  \"8\",
  \"[]\",
  \"Done.\",
  \"There is no tool called clear, only add, at_least, double, unlucky and say.\",
]
"
    ));
    let failed = |test: &str| {
        let folder = Folder::with("shopping.lid", format!("{SHOPPING}\n{ONCE}{test}\n"));
        let ran = folder.lidra(&["check", "shopping.lid"]);
        assert_eq!(ran.code, 1, "{}", ran.err);
        ran.err
    };
    holds_all(&failed("test asking [double(4)] shows [\"9\"]"), &["after \"double(4)\" it showed \"8\"", "expected \"9\""]);
    holds_all(&failed("test asking [double(4)] shows []"), &["asking has 1 call, but shows has 0"]);
    holds_all(&failed("test asking [nothing(4)] shows [\"\"]"), &["nothing here is called nothing"]);
    holds_all(&failed("test asking [double(count: 4)] shows [\"\"]"), &["double has no value called count"]);
    let folder = Folder::with("try.lid", format!("{TOP}fn a() -> Int {{ 1 }}\nfn main(terminal: system.Terminal) {{ terminal.print(\"\") }}\ntest asking [a()] shows [\"1\"]\n"));
    holds_all(&folder.lidra(&["check", "try.lid"]).err, &["asking needs a main that asks for Agents"]);
}
