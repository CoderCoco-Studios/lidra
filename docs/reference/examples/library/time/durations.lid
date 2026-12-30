goal Durations "Show what Duration does."

module Durations for Durations

fn main(terminal: Terminal) {
  terminal.print("{250.milliseconds.in_seconds()}")
  terminal.print("{2.5.seconds.whole_seconds()}")
  terminal.print("{(90.minutes + 30.seconds).in_seconds()}")
  terminal.print("{1.5.hours.in_minutes()}")
  terminal.print("{(90.minutes * 2).in_hours()}")
  terminal.print("{[5.seconds, 2.minutes].sum().in_seconds()}")
  if 90.minutes > 1.hours { terminal.print("longer than an hour") }
  if 60.seconds == 1.minutes { terminal.print("the same length") }
}
