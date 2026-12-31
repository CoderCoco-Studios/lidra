# Screens in one page

A `view` says what the screen shows for the state it is given. A press sends an
`action`, the state changes, and the views are worked out again. `lidra run` opens
the program in a window of its own, or in the browser where no window can open. With no desktop it prints the page's address.

File `shopping.lid`:

```
goal Shopping "A list to tick off in the shop."
  rule no_blanks "An item without a name is not added."

app Shopping for Shopping
  state items: List<Item> = []
  state made: Int = 0

type Item {
  id: Int
  name: Text
  bought: Bool
}

error NoName "Give the item a name."

action add(name: Text) fails NoName
  keeps no_blanks
{
  if name.trimmed().is_empty() { fail NoName }
  made += 1
  items = items.add(Item(id: made, name, bought: false))
}

action switch(id: Int) {
  for at, item in items {
    if item.id == id { items[at] = item.copy(bought: not item.bought) }
  }
}

view Front(shopping: Shopping) {
  Page(title: "Shopping") {
    Column(gap: Medium) {
      NewItem(send: add)
      for item in shopping.items keyed item.id {
        Toggle(label: item.name, on: item.bought, press: switch(item.id))
      }
      if shopping.items.is_empty() { Words("Nothing to buy.", tone: Quiet) }
    }
  }
}

view NewItem(send: fn(Text) -> Action) {
  state draft: Text = ""
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const sent = send(draft)
    draft = ""
    sent
  }
  Row(gap: Small, align: Middle) {
    Field(
      label: "New item",
      text: draft,
      change: Some(typed),
      enter: Some(submit()),
    )
    Button(label: "Add", press: submit(), tone: Strong)
  }
}

fn main(screen: Screen) { screen.run(Front) }

test no_blanks: doing [Press("Add")] shows ["Give the item a name."]
test doing [
  Type(into: "New item", text: "Milk"),
  Press("Add"),
  Press("Milk"),
] shows ["Milk: on"]
```

- **State** of the app is what matters tomorrow. What only one view cares about, such
  as half-typed words, is `state` inside that view.
- **`keyed`** after a `for` in a view tells the rows apart. It is always needed.
- **An action that fails** changes nothing, and its message shows as a notice.
- **Saving:** `screen.run(Front, start: saved, save: fn(app) { ... })`.
  `lidra guide todo_screen` shows it.
- **Slow work**, such as the internet, is a list of `jobs` worked out from the state,
  and one function `work`. `lidra guide headlines` shows both.
- **Looks** are lists: `look: [Fill(Panel), Pad(Medium), Corner(12)]`. `lidra guide
  Trait` lists them. `Placed` puts a thing in a corner of a `Stack`, `Pinned(Bottom)` holds
  it at the edge of the window, and `Popup` shows a view beside a button.
- **Elements:** `Words Readout Prose Progress Button Toggle Field Choice DayField Slider Picker
  Menu Tile Picture Drawing Video Sound Drag Landing Shortcut`. **Rooms** that hold others: `Page
  Column Row Grid Stack Scroll Feed Sheet Popup`. `lidra guide Button` shows what one takes.
- **Tabs:** `Tabs(tabs: [Tab(label: "Tasks", selected: app.at == Tasks, press: show(Tasks)), ...])
  { ... }` holds what the chosen tab shows, picked with a `match`. Exactly one is `selected`.
  `Choice(label:, options: ["Never", "Daily"], chosen:, change:)` picks one text of a list,
  `DayField(label:, day:, change:)` a `Date`, and `Field(kind: Secret)` hides a password. Tests
  use `Pick(label:, option:)`, and `Type` with a day such as `2026-12-26`.
- **JavaScript that draws**, such as a map or 3D, is a view of its own: `import view Map(label:
  Text, places: List<Place>, tell: fn(Place) -> Action) from file "map.js" for Trips`. The file
  has `export function view(place)`, which draws in `place.node` and gives back `show(inputs)`
  and `gone()`. It has no network. A line under the import lets it ask for a device: `device
  "camera" "why"`.
- **Tests** need no browser. `doing [steps] shows [lines]` runs the program and looks for
  each line among those on the screen, and
  `lidra guide Step` lists the steps. `Front(state).read()` gives the lines of one view.
- **In a terminal:** `app Shopping for Shopping on terminal, page` opens in the terminal,
  and `lidra run shopping.lid --on page` in the browser. The views are the same.
  `look: [InTerminal([Hidden])]` leaves something out there. `lidra guide journal`
  shows a whole program.
- **Where it opens:** with no `on`, the program picks a window of its own, or the browser
  where there is no web view, on macOS for now, for JavaScript that draws and for a library
  with `access Browser`. With no desktop it only prints the page's address. To pick another
  place, write `lidra run shopping.lid --on page`, or `on page` in the app line.
- **With the system's own buttons on a computer:** `app Shopping for Shopping on native
  window, window` has GTK's on Linux and Microsoft's on Windows, with no web view. On Windows
  `lidra build shopping.lid` makes a folder, `shopping_window`, that is handed on whole.
- **On an Android phone:** `app Shopping for Shopping on phone, window`, and
  `lidra run shopping.lid --on phone` puts it on the phone that is plugged in, with the
  phone's own buttons. With `app "com.example.shopping" 1.0.0` in `project.lid`,
  `lidra build shopping.lid --android` writes the files to hand out. A phone may end an
  app that is out of sight. Lidra brings it back as it was, and the step `SetAside` tests it.
- **As a web page:** `lidra run shopping.lid --on web` shows it running in the browser alone, and
  `lidra build shopping.lid --page` writes the folder for any web host. `lidra check` says
  what a program uses that a page does not have.
- **More than one of these:** `builds page, android` under the first line of `project.lid`
  has `lidra build shopping.lid` make all it lists. The words are `native`, `linux`, `mac`,
  `windows`, `page`, `wasm` and `android`.
- **Look at your work** with `lidra draw shopping.lid`, which prints the first screen in
  rows of characters. To use an app without seeing it, list `terminal` for it and set
  `LIDRA_ON=lines`: it prints what is on the screen as numbered lines, and you type a number.
