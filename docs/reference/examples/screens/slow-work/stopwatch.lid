goal Stopwatch "Count the seconds while it runs."
  rule stops "No second is counted after Stop."

app Stopwatch for Stopwatch
  state running: Bool = false
  state seconds: Int = 0

type Job = Count

action start() { running = true }
action stop() { running = false }
action tick() { seconds += 1 }

fn jobs(watch: Stopwatch) -> List<Job> {
  if watch.running { [Count] } else { [] }
}

fn work(job: Job, clock: Clock, tell: fn(Action)) -> Action {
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

fn main(screen: Screen, clock: Clock) {
  screen.run(
    Front,
    jobs,
    work: fn(job, tell) { work(job, clock, tell) },
  )
}

test doing [Press("Start")] shows ["Seconds: 60", "Stop"]
test stops: doing [Press("Start"), Press("Stop")] shows ["Seconds: 60", "Start"]
