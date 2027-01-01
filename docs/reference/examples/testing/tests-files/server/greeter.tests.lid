tests for Greeter

test polite {
  const greeter = main.start()
  step "a known path" {
    const hello = greeter.ask(Request.to("/hello?name=Ann"))
    hello.status == 200
    hello.body.to_text() == "Hello, Ann!"
  }
  step "an unknown path" { greeter.ask(Request.to("/bye")).status == 404 }
}

test {
  const greeter = main.start()
  step "it says that it serves" {
    greeter.read() == ["Serving."]
    greeter.ended() == None
  }
  step "five minutes pass, and no real time" {
    greeter.do(Wait(5.minutes))
    greeter.shows("Still serving after five minutes.")
  }
}

test {
  const greeter = main.start(
    settings: system.Settings.mock(words: ["--version"]),
  )
  greeter.ended() == Some(Ran(code: 0, printed: "greeter 1", complained: ""))
}
