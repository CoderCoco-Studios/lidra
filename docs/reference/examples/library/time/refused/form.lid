module Form "Show a misspelled form."

fn run(terminal: system.Terminal, settings: system.Settings) fails NotADate {
  const due = Date(year: 2027, month: 1, day: 5)
  terminal.print(due.to_text(as: "mnth_name day, year"))
  terminal.print(due.to_text(as: "hour:minute"))
  terminal.print(due.to_text(as: settings.words.first() else "year"))
  terminal.print((try Date.read("January 5", as: "month_name day")).to_text())
  terminal.print((try Date.read("20270105", as: "yearmonthday")).to_text())
  terminal.print((try Date.read("2027015", as: "year''month''day")).to_text())
  terminal.print((due + 5.seconds).to_text())
  terminal.print((due + 1).to_text())
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    NotADate as problem => system.exit(1, saying: problem.message)
  }
}
