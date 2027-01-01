module Links "Say which of a list of web addresses still answer."
  rule every_address "Every address gets exactly one line, whatever went wrong."
  rule never_stuck "No address is waited on for more than five seconds."
  choice one_printer "One task prints, fed by a queue. Printing from every task lost: two tasks would share the terminal."
  choice as_they_come "Lines print as answers arrive. The order of the file lost: one slow address would hold back the rest."

const patience = 5.seconds
const at_once = 8

type Finding = Alive(address: Text) | Dead(address: Text, why: Text)

error NoList "Give the name of one file of addresses."
error SomeDead(count: Int) "{count} addresses did not answer."

fn check(net: system.Network, clock: system.Clock, address: Text) -> Finding
  keeps never_stuck
{
  const answer = fn() { try net.get(address) }
  match clock.within(limit: patience, do: answer) {
    _ => Alive(address)
    TooSlow => Dead(address, why: "no answer in time")
    NetworkError(why) => Dead(address, why)
  }
}
test never_stuck {
  const net = system.Network.mock([:], never_answers: ["https://slow.example"])
  const clock = system.Clock.mock()
  const address = "https://slow.example"
  check(net, clock, address) == Dead(address, why: "no answer in time")
}

fn check_all(
  net: system.Network,
  clock: system.Clock,
  addresses: List<Text>,
  found: Queue<Finding>,
)
  keeps every_address
{
  addresses.each_together(
    fn(address) { found.put(check(net, clock, address)) },
    limit: at_once,
  )
  found.finish()
}
test every_address {
  const found: Queue<Finding> = Queue(limit: 10)
  check_all(
    net: system.Network.mock(["https://a.example": "hello"]),
    clock: system.Clock.mock(),
    addresses: ["https://a.example", "https://b.example"],
    found,
  )
  found.waiting == 2
}

fn print_all(terminal: system.Terminal, found: Queue<Finding>) -> Int
  keeps one_printer, as_they_come
{
  var dead = 0
  for finding in found {
    match finding {
      Alive(address) => terminal.print("ok    {address}")
      Dead(address, why) => {
        terminal.print("dead  {address}: {why}")
        dead += 1
      }
    }
  }
  dead
}

fn run(
  terminal: system.Terminal,
  settings: system.Settings,
  files: system.Files,
  net: system.Network,
  clock: system.Clock,
)
  fails NoList, NoSuchFile, FileError, SomeDead
{
  const name = match settings.words {
    [only] => only
    _ => fail NoList
  }
  const addresses = try files.read_text(name).lines()
  const found: Queue<Finding> = Queue(limit: 100)
  together {
    check_all(net, clock, addresses, found)
    const dead = print_all(terminal, found)
  }
  if dead > 0 { fail SomeDead(dead) }
}

fn main(
  terminal: system.Terminal,
  settings: system.Settings,
  files: system.Files,
  net: system.Network,
  clock: system.Clock,
)
  exits 1
{
  match run(terminal, settings, files, net, clock) {
    NoList | NoSuchFile | FileError | SomeDead as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
