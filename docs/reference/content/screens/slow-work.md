---
title: "Slow work: jobs"
summary: How an app with a screen does work that takes time, such as a network request, with a jobs list worked out from the state and a work function.
---

Views and actions cannot wait. A view says what to show now, and an action changes the state at once. Work that takes time, such as asking a server, reading a large file or counting seconds, is a job. The app does not start a job. It says which jobs should be going on for the state it is in, and Lidra starts and stops them to match.

You write two functions and hand them to `screen.run`:

| Function | Type | Says |
| --- | --- | --- |
| `jobs` | `fn(App) -> List<Job>` | For this state, the work that should be going on now |
| `work` | `fn(Job) -> Action` | How to do one job, and the action that reports its result |

`Job` is a type of your own. Any data that can be compared with `==` will do.

## Fetching once

This app shows the weather of a town. Its state says whether the report is loading, has failed or is there:

```lidra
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
```

`jobs` reads the state and lists the work. While the report is `Loading`, the town should be fetched. In any other state nothing should be going on:

```lidra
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
```

`work` does one job with the access it is handed, and gives back an action. It cannot fail: it turns each error into an action too, so the screen always learns how the job ended.

```lidra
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
```

The view shows each case of the state, and `main` hands both functions to `screen.run`:

```lidra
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
```

`main` asks for a `system.Network` and narrows it to one host with `net.only`. The view and the actions never see it. Only `work` can reach the network, and only that host.

## How jobs run

`screen.run` works out `jobs` when it starts and again in each [step](overview.md#one-step-all-or-nothing), and compares the list with the one before.

| On the list | What happens |
| --- | --- |
| A job equal to none on the list before | `work` starts for it, as a task beside the screen |
| A job that stays on the list | Nothing. It runs once while it stays listed, also after its `work` has ended |
| A job no longer on the list | Its task is stopped at its next turn of a loop, its next call or its next wait |
| Two equal jobs on one list | They count as one job |

When `work` gives back its action, the action runs as if a button had sent it, provided the job is still on the list. A late answer, from a job that has left the list, is dropped.

Follow one press of `Lima` through:

1. `go_to("Lima")` sets `town` and sets `report` to `Loading`.
2. `jobs` gives `[Fetch("Lima")]`. That job was not on the list before, so `work` starts.
3. The screen shows `Loading Lima` at once. Nothing waits.
4. `work` comes back with `loaded("Sun, 22 degrees")`. The job is still listed, so the action runs.
5. `report` is `Loaded`, `jobs` gives `[]`, and the screen shows the report.

If the person presses `Oslo` while Lima is loading, `jobs` gives `[Fetch("Oslo")]`. `Fetch("Lima")` has left the list: its task is stopped, and if its answer arrives anyway it is dropped. The screen can never show Lima's weather under Oslo's name.

:::why
When a view or an action starts a request, the program has to remember that it did, cancel it when the person moves on, and ignore an answer that comes too late. Each of those is a line that is often forgotten. A list worked out from the state has none of them: what should be running is a fact about the state, and it can be tested without a network.
:::

Pressing `Refresh` while a report is loading sets `report` to `Loading` again. The list is the same as before, so nothing is asked twice. The rule `asks_once` states this, and the test beside `jobs` proves it by comparing two lists.

To do a job again, make the list differ. A job that has ended and is still listed is not started again. An attempt counter in the state and in the job, `Fetch(town, attempt)`, gives a retry button a new job to start.

## Testing

Because `jobs` is a function of the state and `work` a function of a job, most tests need no screen:

```lidra
test jobs(Weather()) == [Fetch("Oslo")]
test asks_once: jobs(Weather().after(refresh())) == jobs(Weather())
test jobs(Weather().after(loaded("Rain"))) == []
```

```lidra
test {
  const net = system.Network.mock([address("Oslo"): "Rain, 4 degrees"])
  work(job: Fetch("Oslo"), net) == loaded("Rain, 4 degrees")
}
```

`Weather().after(refresh())` is the state after an action. `system.Network.mock` answers from a map of addresses. [Stand-ins for files, clock and network](../testing/stand-ins.md) covers both.

A test of the whole screen makes a mock screen with its steps, and runs the same `screen.run` with a mock network:

```lidra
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
```

At the start of a test and after each step, each job runs until it ends or can go no further, in the order of the list, and the actions they give run before the next step. A test is therefore the same every time it runs.

`lidra draw` and a `test doing [...] shows [...]` run `main` with mock access of every kind it asks for. The mock network answers nothing, so `lidra draw weather.lid` shows the screen after the job has failed:

```console
$ lidra draw weather.lid --rows 9 --columns 80
  Weather

  [ Oslo ] [ Lima ]

  ! https://weather.example.com/Oslo.txt could not be used: nothing answers
    there.

  [ Refresh ]
```

## A job with more to say

A job that reports more than once, such as an open connection, a download with progress or a clock, takes a second parameter, `tell: fn(Action)`. Each call of `tell` runs an action while the job goes on, and comes back when that step has ended.

```lidra
app Stopwatch "Count the seconds while it runs."
  rule stops "No second is counted after Stop."
  state running: Bool = false
  state seconds: Int = 0

type Job = Count

action start() { running = true }
action stop() { running = false }
action tick() { seconds += 1 }

fn jobs(watch: Stopwatch) -> List<Job> {
  if watch.running { [Count] } else { [] }
}

fn work(job: Job, clock: system.Clock, tell: fn(Action)) -> Action {
  match job {
    Count => {
      for _ in 1 to 3600 {
        clock.wait(1.seconds)
        tell(tick())
      }
      stop()
    }
  }
}

view Front(watch: Stopwatch) {
  Page(title: "Stopwatch") {
    Column(gap: Medium) {
      Readout(label: "Seconds", words: "{watch.seconds}")
      if watch.running {
        Button(label: "Stop", press: stop())
      } else {
        Button(label: "Start", press: start(), tone: Strong)
      }
    }
  }
}

fn main(screen: system.Screen, clock: system.Clock) {
  screen.run(
    Front,
    jobs,
    work: fn(job, tell) { work(job, clock, tell) },
  )
}
```

The function value given as `work` takes two values here, `fn(job, tell) { ... }`. That is how `screen.run` knows the job tells.

When `Stop` is pressed, `running` is false and `jobs` gives `[]`. The task is stopped at its next wait, and a `tell` from a job that is no longer listed is dropped. The rule `stops` holds without a line of code for it.

In a test, mock time moves by at most a minute between two steps, so a job that would go on forever can still be tested. The stopwatch ticks 60 times after `Start`, and not once more after `Stop`:

```lidra
test doing [Press("Start")] shows ["Seconds: 60", "Stop"]
test stops: doing [Press("Start"), Press("Stop")] shows ["Seconds: 60", "Start"]
```

## What the checker requires

`jobs` and `work` go together:

```console
$ lidra check stopwatch.lid
stopwatch.lid:41:34: jobs and work go together, and this run is given no work
  fn main(screen: system.Screen) { screen.run(Front, jobs) }
                                   ^
  app Stopwatch: Count the seconds while it runs.
```

`work` lists no errors. Handle each error inside it and give back an action that says what happened:

```lidra
fn work(job: Job, net: system.Network) -> Action fails NetworkError {
  match job {
    Count => set((try net.get("https://example.com/n")).characters.count)
  }
}

view Front(watch: Stopwatch) { Words("{watch.seconds}") }

fn main(screen: system.Screen, net: system.Network) {
  screen.run(
    Front,
    jobs,
    work: fn(job) { try work(job, net) },
  )
}
```

```console
$ lidra check stopwatch.lid
stopwatch.lid:24:11: run needs a function that takes an item of jobs and gives an Action for work, and fn(job) { try work(job, net) } is not one
      work: fn(job) { try work(job, net) },
            ^
  app Stopwatch: Fetch a number.
```

The items of the list are told apart with `==`, so a job cannot hold a function or an access. If `work` meets a bug, the program reports it on standard error and treats the job as ended. The screen goes on.

## In a terminal

`terminal.run`, the loop of an app without a screen, takes the same `jobs` and `work` with the same meaning. [Terminal programs](../platforms/terminal.md) covers that loop.

## See also

- Next: [Elements](elements.md)
- [Screens overview](overview.md)
- [Doing things at once](../guide/at-once.md)
- [Stand-ins for files, clock and network](../testing/stand-ins.md)
- [Network](../library/network.md)
- [Testing a screen](testing.md)
