goal Task "Edit one task: how often it repeats, when it is due, and who is told."
  rule not_past "A task is never due before the first of 2027."
  rule one_place "The app shows the task or the account, never both."

app Task for Task on page, window, terminal
  state place: Place = Details
  state repeat: Text = "Never"
  state due: Option<Date> = None
  state mail: Text = ""
  state phone: Text = ""
  state site: Text = ""
  state hours: Text = ""
  state secret: Text = ""

type Place = Details | Account

error TooEarly "A task cannot be due before 2027."

const first_day = Date(year: 2027, month: 1, day: 1)

action go(there: Place)
  keeps one_place
{
  place = there
}

action repeats(option: Text) { repeat = option }

action falls(day: Date) fails TooEarly
  keeps not_past
{
  if day < first_day { fail TooEarly }
  due = Some(day)
}

action mailed(text: Text) { mail = text }
action phoned(text: Text) { phone = text }
action sited(text: Text) { site = text }
action timed(text: Text) { hours = text }
action locked(text: Text) { secret = text }

view Front(task: Task) {
  Page(title: "Task") {
    Tabs(tabs: [
      Tab(
        label: "Details",
        selected: task.place == Details,
        press: go(Details),
      ),
      Tab(
        label: "Account",
        selected: task.place == Account,
        press: go(Account),
      ),
    ]) {
      match task.place {
        Details => Column(gap: Small) {
          Choice(
            label: "Repeat",
            options: ["Never", "Daily", "Weekly"],
            chosen: task.repeat,
            change: repeats,
          )
          DayField(label: "Due", day: task.due, change: falls)
          Field(
            label: "Hours",
            text: task.hours,
            change: Some(timed),
            kind: Number,
          )
        }
        Account => Column(gap: Small) {
          Field(
            label: "Email",
            text: task.mail,
            change: Some(mailed),
            kind: Email,
          )
          Field(
            label: "Phone",
            text: task.phone,
            change: Some(phoned),
            kind: Phone,
          )
          Field(
            label: "Site",
            text: task.site,
            change: Some(sited),
            kind: WebAddress,
          )
          Field(
            label: "Password",
            text: task.secret,
            change: Some(locked),
            kind: Secret,
          )
        }
      }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test Front(Task()).read() == [
  "Task",
  "Details: chosen",
  "Account",
  "Repeat: Never",
  "Due:",
  "Hours:",
]
test doing [
  Pick(label: "Repeat", option: "Daily"),
  Type(into: "Due", text: "2027-03-01"),
  Type(into: "Hours", text: "1.5"),
] shows ["Repeat: Daily", "Due: 2027-03-01", "Hours: 1.5"]
test not_past: doing [Type(into: "Due", text: "2026-12-26")] shows [
  "A task cannot be due before 2027.",
  "Due:",
]
test one_place: doing [
  Press("Account"),
  Type(into: "Password", text: "pear"),
] shows ["Account: chosen", "Password: hidden"]
