app Headlines "Show today's headlines, and say plainly when they cannot be fetched."
  rule never_blank "The screen always says whether it is loading, has failed or has the headlines."
  rule never_stuck "The network is waited on for ten seconds at most."
  rule asks_once "Pressing Refresh while the headlines are loading does not ask again."
  state feed: Feed = Loading
  state reading: Option<Story> = None

type Story {
  id: Int
  title: Text
  body: Text
}

type Feed = Loading | Failed(why: Text) | Loaded(stories: List<Story>)

type Job = Fetch

const address = "https://news.example.com/today.json"
const patience = 10.seconds
const rain = Story(id: 1, title: "Rain at last", body: "It rained all night.")

action refresh() { feed = Loading }
action loaded(stories: List<Story>) { feed = Loaded(stories) }
action failed(why: Text) { feed = Failed(why) }
action open_story(story: Story) { reading = Some(story) }
action close_story() { reading = None }

fn jobs(headlines: Headlines) -> List<Job>
  keeps asks_once
{
  match headlines.feed {
    Loading => [Fetch]
    Failed | Loaded => []
  }
}
test jobs(Headlines()) == [Fetch]
test asks_once {
  const before = Headlines()
  const pressed = before.after(refresh())
  jobs(pressed) == jobs(before)
}

fn work(job: Job, net: system.Network, clock: system.Clock) -> Action
  keeps never_stuck
{
  const ask = fn() { try net.get(address) }
  match job {
    Fetch => match clock.within(limit: patience, do: ask) {
      answer => told(answer)
      TooSlow => failed("No answer in ten seconds.")
      NetworkError as problem => failed(problem.message)
    }
  }
}
test {
  const net = system.Network.mock([address: Json.write([rain])])
  work(job: Fetch, net, clock: system.Clock.mock()) == loaded([rain])
}
test never_stuck {
  const net = system.Network.mock([:], never_answers: [address])
  const told_late = failed("No answer in ten seconds.")
  work(job: Fetch, net, clock: system.Clock.mock()) == told_late
}

fn told(answer: Text) -> Action {
  match stories_in(answer) {
    stories => loaded(stories)
    BadJson => failed("The answer could not be read.")
  }
}
test told("not json") == failed("The answer could not be read.")

fn stories_in(answer: Text) -> List<Story> fails BadJson {
  try Json.read(answer)
}

view Front(headlines: Headlines) {
  match headlines.reading {
    None => FrontPage(headlines.feed)
    Some(story) => StoryPage(story)
  }
}
test never_blank: Front(Headlines()).read() == [
  "Headlines",
  "Loading the headlines.",
  "Refresh",
]

view FrontPage(feed: Feed)
  keeps never_blank
{
  Page(title: "Headlines") {
    Column(gap: Medium) {
      match feed {
        Loading => Words("Loading the headlines.")
        Failed(why) => Trouble(why)
        Loaded(stories) => Stories(stories)
      }
      Button(label: "Refresh", press: refresh())
    }
  }
}

view Trouble(why: Text) {
  Words("Could not load the headlines.", tone: Danger)
  Words(why)
}

view Stories(stories: List<Story>) {
  if stories.is_empty() { Words("No headlines today.") }
  for story in stories keyed story.id {
    Button(label: story.title, press: open_story(story), tone: Quiet)
  }
}

view StoryPage(story: Story) {
  Page(title: story.title, back: Some(close_story())) {
    Words(story.body)
  }
}

fn main(screen: system.Screen, net: system.Network, clock: system.Clock) {
  const news = net.only("news.example.com")
  screen.run(
    Front,
    jobs,
    work: fn(job) { work(job, net: news, clock) },
  )
}

test never_blank: doing [] shows ["Could not load the headlines."]
test {
  const net = system.Network.mock([address: Json.write([rain])])
  const screen = system.Screen.mock(steps: [Press("Rain at last")])
  screen.run(
    Front,
    jobs,
    work: fn(job) { work(job, net, clock: system.Clock.mock()) },
  )
  screen.read() == ["Rain at last", "It rained all night."]
}
test {
  const net = system.Network.mock([address: Json.write([rain])])
  const screen = system.Screen.mock(steps: [Press("Rain at last"), Back])
  screen.run(
    Front,
    jobs,
    work: fn(job) { work(job, net, clock: system.Clock.mock()) },
  )
  screen.read() == ["Headlines", "Rain at last", "Refresh"]
}
