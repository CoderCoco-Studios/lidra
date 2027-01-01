app Weather "Show the weather of a town, and say plainly when it cannot be fetched."
  rule never_blank "The screen always says whether it is loading, has failed or has the weather."
  rule asks_once "Pressing Refresh while the weather is loading does not ask again."
  state town: Text = "Oslo"
  state report: Report = Loading

type Report = Loading | Failed(why: Text) | Loaded(words: Text)

type Job = Fetch(town: Text)

action refresh() { report = Loading }
action loaded(words: Text) { report = Loaded(words) }
action failed(why: Text) { report = Failed(why) }

action go_to(name: Text) {
  town = name
  report = Loading
}

fn address(town: Text) -> Text { "https://weather.example.com/{town}.txt" }

fn jobs(weather: Weather) -> List<Job>
  keeps asks_once
{
  match weather.report {
    Loading => [Fetch(weather.town)]
    Failed | Loaded => []
  }
}
test jobs(Weather()) == [Fetch("Oslo")]
test asks_once: jobs(Weather().after(refresh())) == jobs(Weather())
test jobs(Weather().after(loaded("Rain"))) == []

fn work(job: Job, net: system.Network) -> Action {
  match job {
    Fetch(town) => match net.get(address(town)) {
      words => loaded(words)
      NetworkError as problem => failed(problem.message)
    }
  }
}
test {
  const net = system.Network.mock([address("Oslo"): "Rain, 4 degrees"])
  work(job: Fetch("Oslo"), net) == loaded("Rain, 4 degrees")
}

view Front(weather: Weather)
  keeps never_blank
{
  Page(title: "Weather") {
    Column(gap: Medium) {
      Row(gap: Small) {
        for name in ["Oslo", "Lima"] keyed name {
          Button(label: name, press: go_to(name))
        }
      }
      match weather.report {
        Loading => Progress(label: "Loading {weather.town}")
        Failed(why) => Words(why, tone: Danger)
        Loaded(words) => Readout(label: weather.town, words)
      }
      Button(label: "Refresh", press: refresh(), tone: Quiet)
    }
  }
}
test never_blank: Front(Weather()).read() == [
  "Weather",
  "Oslo",
  "Lima",
  "Loading Oslo",
  "Refresh",
]

fn main(screen: system.Screen, net: system.Network) {
  const weather = net.only("weather.example.com")
  screen.run(
    Front,
    jobs,
    work: fn(job) { work(job, net: weather) },
  )
}

test {
  const net = system.Network.mock([
    address("Oslo"): "Rain, 4 degrees",
    address("Lima"): "Sun, 22 degrees",
  ])
  const screen = system.Screen.mock(steps: [Press("Lima")])
  screen.run(
    Front,
    jobs,
    work: fn(job) { work(job, net) },
  )
  screen.read() == [
    "Weather",
    "Oslo",
    "Lima",
    "Lima: Sun, 22 degrees",
    "Refresh",
  ]
}
