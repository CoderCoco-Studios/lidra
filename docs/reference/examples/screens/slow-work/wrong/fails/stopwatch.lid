goal Stopwatch "Fetch a number."

app Stopwatch for Stopwatch
  state seconds: Int = 0

type Job = Count

action set(count: Int) { seconds = count }

fn jobs(watch: Stopwatch) -> List<Job> {
  if watch.seconds == 0 { [Count] } else { [] }
}

fn work(job: Job, net: Network) -> Action fails NetworkError {
  match job {
    Count => set((try net.get("https://example.com/n")).characters.count)
  }
}

view Front(watch: Stopwatch) { Words("{watch.seconds}") }

fn main(screen: Screen, net: Network) {
  screen.run(
    Front,
    jobs,
    work: fn(job) { try work(job, net) },
  )
}
