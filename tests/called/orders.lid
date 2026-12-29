goal Orders "Keep the orders of a shop."

module Orders for Orders

export error Missing(name: Text) "There is no order {name}."

export fn save(name: Text, lines: List<Text>, files: Files) fails FileError {
  try files.write_text(name, text: lines.join("\n"))
}

export fn load(
  name: Text,
  files: Files,
) -> List<Text> fails Missing, FileError {
  match files.read_text(name) {
    text => text.lines()
    NoSuchFile => fail Missing(name)
    FileError(name: path, why) => fail FileError(name: path, why)
  }
}

export fn wait_for(
  time: Duration,
  clock: Clock,
  tell: fn(done: Int) -> Bool,
) -> Int {
  var done = 0
  while tell(done) {
    clock.wait(time)
    done += 1
  }
  done
}

export fn greet(terminal: Terminal) -> Text {
  terminal.print("Who is it?")
  terminal.ask("> ") else "nobody"
}

export fn count_words(
  text: Text,
  programs: Programs,
) -> Text fails ProgramError {
  const ran = try programs.run("wc", words: ["-w"], typed: text)
  ran.printed.trimmed()
}

export fn fetch(address: Text, network: Network) -> Text fails NetworkError {
  try network.get(address)
}

export fn setting(name: Text, settings: Settings) -> Text {
  const found = settings.variable(name) else "none"
  "{found} {settings.words.count}"
}

export fn dice(random: Random) -> Bool {
  const n = random.whole(1 to 6)
  n >= 1 and n <= 6
}

export fn plain(n: Int) -> Int { n + 1 }
