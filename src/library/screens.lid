
export type Screen native
export type Action native
type Memory native
type Memo native
fn new_memo() -> Memo native "new_memo"
fn Memo.start(changed: List<Text>) native "memo_start"
fn Memo.forget() native "memo_forget"
fn Memo.begin(path: Text, shows: View) -> Option<List<Node>> native "memo_begin"
fn Memo.finish(nodes: List<Node>) native "memo_finish"

export type View { nodes: fn(Place) -> List<Node> }
type Place {
  path: Text
  kept: Map<Text, Memory>
  memo: Option<Memo>
}
type Node {
  place: Text
  what: Element
  look: List<Trait>
  inside: List<Node>
}
type Acted {
  memory: Memory
  then: Option<Action>
}
type Element =
  Keeper(memory: Memory, act: fn(Action) -> Acted)
  | Room(across: Bool, gap: Measure, align: Align, wrap: Bool)
  | AWords(words: Text, tone: Tone)
  | AProse(parts: List<Wording>)
  | AReadout(label: Text, words: Text)
  | AButton(label: Text, press: Action, tone: Tone, copies: Option<Text>)
  | APicker(label: Text, given: fn(List<Given>) -> Action, tone: Tone)
  | AShortcut(label: Text, keys: List<Key>, press: Action)
  | AToggle(label: Text, on: Bool, press: Action)
  | AField(label: Text, text: Text, lines: Int, offers: List<Text>, change: Option<fn(Text) -> Action>, done: Option<fn(Text) -> Action>, enter: Option<Action>, kind: Kind)
  | APage(title: Text, back: Option<Action>, address: Option<Text>)
  | ATile(label: Text, press: Action, selected: Option<Bool>)
  | ASlider(label: Text, value: Decimal, least: Decimal, most: Decimal, change: fn(Decimal) -> Action)
  | ATabs(tabs: List<Tab>)
  | AChoice(label: Text, options: List<Text>, chosen: Text, change: fn(Text) -> Action)
  | ADayField(label: Text, day: Option<Date>, change: fn(Date) -> Action)
  | APicture(label: Text, from: Source)
  | AGrid(columns: List<Columns>, gap: Measure, align: Align)
  | AStack(align: Align)
  | AScroll(along: Along, label: Option<Text>)
  | ASheet(title: Text, close: Option<Action>)
  | AMenu(label: Text, list: List<Trait>)
  | APopup(side: Side, align: Align, close: Action)
  | AFeed(label: Text)
  | AProgress(label: Text, part: Option<Decimal>)
  | AHint(words: Text)
  | ADrawing(label: Text, draw: fn(Size) -> List<Shape>, frame: Option<fn(Tick) -> Action>)
  | AShape(label: Text, press: Option<Action>)
  | ADrag(label: Text, along: Along, drop: fn(Drop) -> Action)
  | ALanding(label: Text, given: Option<fn(List<Given>) -> Action>)
  | AVideo(label: Text, from: Source, playing: Bool, at: Duration, volume: Decimal, captions: Option<Captions>, tell: fn(Played) -> Action, controls: Controls)
  | ASound(from: Source, playing: Bool, volume: Decimal, again: Bool, tell: Option<fn(Played) -> Action>)
  | AFrame(label: Text, file: Int, devices: List<Text>, inputs: List<Input>)
type Input = Holds(holding: Holding) | Hears(name: Text, take: fn(Text) -> Hearing)
type Holding = Known(name: Text, value: Text) | InBytes(name: Text, value: Bytes) | InNumbers(name: Text, value: Bytes)
type Hearing = Fits(does: Action) | Misfits(why: Text)

export type Kind = Plain | Email | Number | Phone | WebAddress | Secret
export type Tab = Tab(label: Text, selected: Bool, press: Action) | Pictured(label: Text, selected: Bool, press: Action, picture: Source)
export type Tone = Plain | Strong | Quiet | Danger
export type Measure = Tiny | Small | Medium | Large | Huge | Exactly(points: Decimal)
export type Align = Start | Middle | End | Stretch
export type Along = Across | Down | Both
export type Side = Top | Bottom | Start | End
export type Columns = Fit | Share(parts: Decimal) | Exactly(points: Decimal)

export type Paint =
  Paper
  | Panel
  | Well
  | Accent
  | Alert
  | Ink
  | Soft
  | Tint(light: Int, dark: Int)
  | Blend(from: Paint, end: Paint, turn: Decimal)
export type Shading = Flat | Soft | Lifted
export type Weighing = Light | Regular | Bold
export type Curve = Linear | EaseIn | EaseOut | EaseBoth
export type How = Spring(bounce: Decimal) | Timed(over: Duration, curve: Curve) | Still
export type Again = Once | Times(count: Int) | Forever
export type Stage {
  look: List<Trait>
  how: How
}
export type Trait =
  Fill(paint: Paint)
  | Edge(paint: Paint, wide: Decimal)
  | Corner(points: Decimal)
  | Shade(shading: Shading)
  | Blur(points: Decimal)
  | Fade(shown: Decimal)
  | Face(font: PackedFile)
  | Letter(size: Measure)
  | Weight(weighing: Weighing)
  | Inked(paint: Paint)
  | Pad(size: Measure)
  | Width(points: Decimal)
  | Height(points: Decimal)
  | Share(parts: Decimal)
  | Hidden
  | Stick(side: Side)
  | Placed(across: Align, down: Align)
  | Pinned(side: Side)
  | Shift(across: Decimal, down: Decimal)
  | Turn(degrees: Decimal)
  | Scale(times: Decimal)
  | Like(look: List<Trait>)
  | Pressed(look: List<Trait>)
  | Hovered(look: List<Trait>)
  | Focused(look: List<Trait>)
  | Disabled(look: List<Trait>)
  | Selected(look: List<Trait>)
  | Dark(look: List<Trait>)
  | Narrow(look: List<Trait>)
  | Roomy(look: List<Trait>)
  | Moves(how: How)
  | Entering(look: List<Trait>)
  | Leaving(look: List<Trait>)
  | Same(name: Text)
  | Tied(to: Text, from: Decimal, end: Decimal, look: List<Trait>)
  | Stages(stages: List<Stage>, again: Again)
  | Calm(look: List<Trait>)
  | Dragged(look: List<Trait>)
  | InTerminal(look: List<Trait>)
  | InWindow(look: List<Trait>)

export type Theme {
  paper: Paint
  panel: Paint
  well: Paint
  accent: Paint
  alert: Paint
  ink: Paint
  soft: Paint
  narrow: Decimal
  roomy: Decimal
  rule own_colors "Each color of a theme is a Tint." { [paper, panel, well, accent, alert, ink, soft].filter(fn(paint) { not is_tint(paint) }).is_empty() }
  rule ink_reads "Ink must stand out on Paper, Panel and Well." { [paper, panel, well].filter(fn(fill) { not tints_apart(ink, fill) }).is_empty() }
  rule fills_read "Ink or Paper must stand out on Accent and Alert." { [accent, alert].filter(fn(fill) { not tints_apart(ink, fill) and not tints_apart(ink: paper, fill) }).is_empty() }
}
export fn standard_theme() -> Theme {
  Theme(
    paper: Tint(light: 0xFFFFFF, dark: 0x121316),
    panel: Tint(light: 0xF4F5F6, dark: 0x1C1E22),
    well: Tint(light: 0xE9EAEC, dark: 0x26292E),
    accent: Tint(light: 0x0B57D0, dark: 0x8AB4F8),
    alert: Tint(light: 0xB3261E, dark: 0xF2B8B5),
    ink: Tint(light: 0x17181A, dark: 0xF2F3F5),
    soft: Tint(light: 0x55585E, dark: 0xB4B8BF),
    narrow: 600,
    roomy: 840,
  )
}

export type PackedFile {
  name: Text
  number: Int
}
fn PackedFile.bytes -> Bytes { packed_bytes(self.number) }
fn packed_bytes(number: Int) -> Bytes native "packed_bytes"
export type Source = Packed(file: PackedFile) | At(address: Text)

export type Size {
  wide: Decimal
  tall: Decimal
}
export type Point {
  across: Decimal
  down: Decimal
}
export type Leg = Straight(end: Point) | Curve(by: Point, then: Point, end: Point)
export type Shape =
  Box(left: Decimal, top: Decimal, wide: Decimal, tall: Decimal)
  | Oval(left: Decimal, top: Decimal, wide: Decimal, tall: Decimal)
  | Line(from: Point, end: Point)
  | Path(from: Point, legs: List<Leg>, closed: Bool)
  | Letters(words: Text, place: Point, anchor: Align)
  | Image(from: Source, left: Decimal, top: Decimal, wide: Decimal, tall: Decimal)
  | Painted(look: List<Trait>, shapes: List<Shape>)
  | Part(label: Text, shapes: List<Shape>)
  | Spot(label: Text, press: Action, shapes: List<Shape>)
export type Tick {
  passed: Duration
  held: Set<Key>
  pressed: List<Key>
  pointer: Option<Point>
}
export type Key =
  ArrowLeft
  | ArrowRight
  | ArrowUp
  | ArrowDown
  | Space
  | EnterKey
  | Escape
  | Tab
  | Backspace
  | Delete
  | Home
  | EndKey
  | PageUp
  | PageDown
  | ShiftKey
  | ControlKey
  | AltKey
  | CommandKey
  | Character(letter: Text)
  | Numbered(number: Int)

export type Drop {
  across: Decimal
  down: Decimal
  speed_across: Decimal
  speed_down: Decimal
  onto: Option<Text>
}
export type Played = Ready(length: Option<Duration>) | Started | Stopped | Reached(place: Duration) | Waiting | Ended | Failed(why: Text)
export type Captions {
  from: Source
  language: Text
}
export type Controls = Ours | Standard
export type Wording = Plain(words: Text) | Styled(words: Text, look: List<Trait>) | Link(words: Text, press: Action)
export type Given {
  name: Text
  kind: Text
  bytes: Bytes
}
export type Did {
  name: Text
  values: Json
  place: Text
}

export type Step =
  Press(label: Text)
  | Type(into: Text, text: Text)
  | Enter(label: Text)
  | Back
  | Slide(label: Text, value: Decimal)
  | Pick(label: Text, option: Text)
  | LetGo(label: Text, across: Decimal, down: Decimal, onto: Option<Text>)
  | Frames(count: Int, held: Set<Key>)
  | Tell(label: Text, event: Played)
  | Give(label: Text, files: List<Given>)
  | Hears(label: Text, input: Text, value: Text)
  | Open(address: Text)
  | Say(line: Text)
  | Wait(time: Duration)
  | SetAside

export view Words(words: Text, tone: Tone = Plain, look: List<Trait> = []) { lone(what: AWords(words, tone), look) }
export view Readout(label: Text, words: Text, look: List<Trait> = []) { lone(what: AReadout(label, words), look) }
export view Prose(parts: List<Wording>, look: List<Trait> = []) { lone(what: AProse(parts), look) }
export view Button(label: Text, press: Action, tone: Tone = Plain, copies: Option<Text> = None, look: List<Trait> = []) { lone(what: AButton(label, press, tone, copies), look) }
export view Picker(label: Text, given: fn(List<Given>) -> Action, tone: Tone = Plain, look: List<Trait> = []) { lone(what: APicker(label, given, tone), look) }
export view Shortcut(label: Text, keys: List<Key>, press: Action) { lone(what: AShortcut(label, keys, press), look: []) }
export view Toggle(label: Text, on: Bool, press: Action, look: List<Trait> = []) { lone(what: AToggle(label, on, press), look) }
export view Field(label: Text, text: Text, change: Option<fn(Text) -> Action> = None, done: Option<fn(Text) -> Action> = None, enter: Option<Action> = None, lines: Int = 1, offers: List<Text> = [], kind: Kind = Plain, look: List<Trait> = []) {
  lone(what: AField(label, text, lines: if kind is Secret { 1 } else { lines }, offers, change, done, enter, kind), look)
}
export view Tabs(tabs: List<Tab>, look: List<Trait> = [], inside: View) { around(what: ATabs(tabs), look, inside) }
export view Choice(label: Text, options: List<Text>, chosen: Text, change: fn(Text) -> Action, look: List<Trait> = []) { lone(what: AChoice(label, options, chosen, change), look) }
export view DayField(label: Text, day: Option<Date>, change: fn(Date) -> Action, look: List<Trait> = []) { lone(what: ADayField(label, day, change), look) }
export view Row(gap: Measure = Exactly(0), align: Align = Start, wrap: Bool = false, look: List<Trait> = [], inside: View) { around(what: Room(across: true, gap, align, wrap), look, inside) }
export view Column(gap: Measure = Exactly(0), align: Align = Start, wrap: Bool = false, look: List<Trait> = [], inside: View) { around(what: Room(across: false, gap, align, wrap), look, inside) }
export view Page(title: Text, back: Option<Action> = None, address: Option<Text> = None, look: List<Trait> = [], inside: View) { around(what: APage(title, back, address), look, inside) }
export view Grid(columns: List<Columns>, gap: Measure = Exactly(0), align: Align = Start, look: List<Trait> = [], inside: View) { around(what: AGrid(columns, gap, align), look, inside) }
export view Stack(align: Align = Start, look: List<Trait> = [], inside: View) { around(what: AStack(align), look, inside) }
export view Scroll(along: Along = Down, label: Option<Text> = None, look: List<Trait> = [], inside: View) { around(what: AScroll(along, label), look, inside) }
export view Sheet(title: Text, close: Option<Action> = None, look: List<Trait> = [], inside: View) { around(what: ASheet(title, close), look, inside) }
export view Menu(label: Text, look: List<Trait> = [], list: List<Trait> = [], inside: View) { around(what: AMenu(label, list), look, inside) }
export view Popup(shows: View, open: Bool, close: Action, side: Side = Bottom, align: Align = Start, look: List<Trait> = [], inside: View) {
  around(what: Room(across: false, gap: Exactly(0), align: Start, wrap: false), look: [], inside)
  if open { around(what: APopup(side, align, close), look, inside: shows) }
}
export view Feed(label: Text, look: List<Trait> = [], inside: View) { around(what: AFeed(label), look, inside) }
export view Progress(label: Text, part: Option<Decimal> = None, look: List<Trait> = []) { lone(what: AProgress(label, part), look) }
export view Hint(words: Text, look: List<Trait> = [], inside: View) {
  around(what: Room(across: false, gap: Exactly(0), align: Start, wrap: false), look: [], inside)
  lone(what: AHint(words), look)
}
export view Tile(label: Text, press: Action, selected: Option<Bool> = None, look: List<Trait> = [], inside: View) { around(what: ATile(label, press, selected), look, inside) }
export view Slider(label: Text, value: Decimal, most: Decimal, change: fn(Decimal) -> Action, least: Decimal = 0, look: List<Trait> = []) { lone(what: ASlider(label, value, least, most, change), look) }
export view Picture(label: Text, from: Source, look: List<Trait> = []) { lone(what: APicture(label, from), look) }
export view Drawing(label: Text, draw: fn(Size) -> List<Shape>, frame: Option<fn(Tick) -> Action> = None, look: List<Trait> = []) { lone(what: ADrawing(label, draw, frame), look) }
export view Drag(label: Text, along: Along, drop: fn(Drop) -> Action, look: List<Trait> = [], inside: View) { around(what: ADrag(label, along, drop), look, inside) }
export view Landing(label: Text, given: Option<fn(List<Given>) -> Action> = None, look: List<Trait> = [], inside: View) { around(what: ALanding(label, given), look, inside) }
export view Video(label: Text, from: Source, playing: Bool, at: Duration, volume: Decimal, captions: Option<Captions>, tell: fn(Played) -> Action, controls: Controls = Ours, look: List<Trait> = []) {
  lone(what: AVideo(label, from, playing, at, volume, captions, tell, controls), look)
}
export view Sound(from: Source, playing: Bool, volume: Decimal = 1, again: Bool = false, tell: Option<fn(Played) -> Action> = None) { lone(what: ASound(from, playing, volume, again, tell), look: []) }

fn framed(label: Text, file: Int, devices: List<Text>, inputs: List<Input>, look: List<Trait>) -> View { lone(what: AFrame(label, file, devices, inputs), look) }
fn holds<T: Data>(name: Text, value: T) -> Input { Holds(Known(name, value: Json.write(value))) }
fn holds_bytes(name: Text, value: Bytes) -> Input { Holds(InBytes(name, value)) }
fn holds_numbers(name: Text, value: List<Float32>) -> Input { Holds(InNumbers(name, value: number_bytes(value))) }
fn number_bytes(value: List<Float32>) -> Bytes native "number_bytes"
fn hears_as<T: Data>(name: Text, take: fn(T) -> Action) -> Input {
  Hears(name, take: fn(words) {
    const value: T = match Json.read(words) {
      all => all
      BadJson(at, why) => return Misfits("{at}: {why}")
    }
    Fits(take(value))
  })
}

fn lone(what: Element, look: List<Trait>) -> View {
  View(fn(place) { [Node(place: place.path, what, look, inside: [])] })
}
fn around(what: Element, look: List<Trait>, inside: View) -> View {
  View(fn(place) { [Node(place: place.path, what, look, inside: inside.nodes(place_inside(place, step: "in")))] })
}

fn place_inside(place: Place, step: Text) -> Place { place.copy(path: "{place.path}/{step}") }
fn place_memory(place: Place) -> Option<Memory> { place.kept[place.path] }
fn key_seen(keys: Set<Text>, key: Text) -> Bool { keys.contains(key) }
fn key_added(keys: Set<Text>, key: Text) -> Set<Text> { keys.add(key) }
fn no_keys() -> Set<Text> { Set([]) }
fn nodes_with(nodes: List<Node>, shows: View, place: Place, step: Text) -> List<Node> {
  var all = nodes
  for node in worked_out(shows, place: place_inside(place, step)) { all = all.add(node) }
  all
}
fn worked_out(shows: View, place: Place) -> List<Node> {
  const memo = place.memo else return shows.nodes(place)
  if memo.begin(path: place.path, shows) is Some(before) { return before }
  const made = shows.nodes(place)
  memo.finish(made)
  made
}
fn keeping(place: Place, memory: Memory, act: fn(Action) -> Acted, inside: List<Node>) -> List<Node> {
  [Node(place: place.path, what: Keeper(memory, act), look: [], inside)]
}

fn action_place(asked: Action) -> Option<Text> native "action_place"

type Typing {
  own: Text
  given: Text
  told: Option<Text>
  changed: Bool
}

fn View.read(room: Size = Size(wide: 300, tall: 150)) -> List<Text> {
  const nodes = self.nodes(Place(path: "", kept: [:], memo: None))
  one_is_chosen(everything(nodes, before: []))
  lines_of(nodes: visible(nodes, about: Around(width: 800, room, theme: standard_theme(), terminal: terminal_first()), before: []), typing: [:])
}

fn View.drawn(columns: Int = 80, rows: Int = 24) -> List<Text> {
  drawn_as(nodes: self.nodes(Place(path: "", kept: [:], memo: None)), notice: None, theme: standard_theme(), columns, rows)
}

type Around {
  width: Decimal
  room: Size
  theme: Theme
  terminal: Bool
}
fn terminal_first() -> Bool native "terminal_first"
type Worn {
  hidden: Bool
  width: Option<Decimal>
  sized: Bool
  fill: Option<Paint>
  ink: Option<Paint>
  large: Bool
  blurred: Bool
  placed: Bool
}
fn bare() -> Worn { Worn(hidden: false, width: None, sized: false, fill: None, ink: None, large: false, blurred: false, placed: false) }

recursive fn worn(look: List<Trait>, holds: List<Text>, before: Worn) -> Worn ends "At a look with no look inside." {
  var all = before
  for trait in look {
    all = match trait {
      Hidden => all.copy(hidden: true)
      Fill(paint) => all.copy(fill: Some(paint))
      Inked(paint) => all.copy(ink: Some(paint))
      Letter(size) => all.copy(large: is_large(size))
      Width(points) => all.copy(width: Some(points), sized: true)
      Height => all.copy(sized: true)
      Blur => all.copy(blurred: true)
      Placed(across, down) => all.copy(sized: all.sized or across != Stretch or down != Stretch, placed: true)
      Pinned => all.copy(sized: true)
      _ => all
    }
    if variant(trait) is Some(inner) {
      if inner.name == "" or holds.contains(inner.name) { all = worn(look: inner.look, holds, before: all) }
    }
  }
  all
}
fn is_large(size: Measure) -> Bool {
  match size {
    Large | Huge => true
    Exactly(points) => points >= 24
    Tiny | Small | Medium => false
  }
}

fn dressed(node: Node, about: Around, dark: Bool) -> Worn {
  var holds: List<Text> = []
  if dark { holds = holds.add("Dark") }
  holds = holds.add(if about.terminal { "InTerminal" } else { "InWindow" })
  if about.width < about.theme.narrow { holds = holds.add("Narrow") }
  if about.width >= about.theme.roomy { holds = holds.add("Roomy") }
  const chosen = match node.what {
    ATile(selected) => selected == Some(true)
    AToggle(on) => on
    _ => false
  }
  if chosen { holds = holds.add("Selected") }
  worn(look: if node.look.is_empty() { plain_look(node.what) } else { node.look }, holds, before: bare())
}
fn plain_look(what: Element) -> List<Trait> {
  match what {
    AWords(tone) => match tone {
      Quiet => [Inked(Soft)]
      Danger => [Inked(Alert)]
      Plain | Strong => []
    }
    AButton(tone) => match tone {
      Plain => [Fill(Panel)]
      Strong => [Fill(Accent)]
      Danger => [Fill(Alert)]
      Quiet => []
    }
    ATile | ASheet | AMenu | APopup => [Fill(Panel)]
    AField | AChoice | ADayField => [Fill(Well)]
    AHint => [Fill(Ink)]
    APage => [Fill(Paper)]
    _ => []
  }
}

recursive fn flat(nodes: List<Node>, before: List<Node>) -> List<Node> ends "At what is not a view's own memory." {
  var all = before
  for node in nodes { all = if node.what is Keeper { flat(nodes: node.inside, before: all) } else { all.add(node) } }
  all
}

recursive fn visible(nodes: List<Node>, about: Around, before: List<Node>) -> List<Node> ends "At what holds nothing." {
  var all = before
  for node in flat(nodes, before: []) {
    const look = dressed(node, about, dark: false)
    if look.hidden { continue }
    all = all.add(node.copy(inside: []))
    if node.what is ADrawing(label, draw) { all = parts(shapes: draw(about.room), of: label, place: node.place, before: all) }
    if node.what is ATile { continue }
    const within = about.copy(width: list_width(node, about) else look.width else about.width)
    if node.what is AGrid(columns) {
      for cell in cells(nodes: node.inside, columns, about: within) { all = visible(nodes: [cell.node], about: within.copy(width: cell.width), before: all) }
    } else { all = visible(nodes: node.inside, about: within, before: all) }
  }
  all
}

type Cell {
  node: Node
  width: Decimal
}
fn cells(nodes: List<Node>, columns: List<Columns>, about: Around) -> List<Cell> {
  var spare = about.width
  var shares: Decimal = 0
  for column in columns {
    match column {
      Exactly(points) => spare = spare - points
      Share(parts) => shares = shares + parts
      Fit => {}
    }
  }
  var all: List<Cell> = []
  var count = 0
  for node in flat(nodes, before: []) {
    if dressed(node, about, dark: false).hidden { continue }
    if takes_no_room(node.what) {
      all = all.add(Cell(node, width: about.width))
      continue
    }
    const turn = match count.remainder(columns.count) {
      at => at
      DivideByZero => 0
    }
    const column = columns[turn] else Fit
    const width = match column {
      Exactly(points) => points
      Share(parts) => if shares == 0 { about.width } else { spare * parts / shares }
      Fit => about.width
    }
    all = all.add(Cell(node, width))
    count += 1
  }
  all
}
fn takes_no_room(what: Element) -> Bool {
  match what {
    AHint | APopup | ASheet | AShortcut | ASound => true
    _ => false
  }
}
fn list_of(node: Node, about: Around, dark: Bool) -> Option<Worn> {
  match node.what {
    AMenu(list) => Some(dressed(node: node.copy(look: list), about, dark))
    _ => None
  }
}
fn list_width(node: Node, about: Around) -> Option<Decimal> {
  const list = list_of(node, about, dark: false) else return None
  list.width
}

fn parts(shapes: List<Shape>, of: Text, place: Text, before: List<Node>) -> List<Node> {
  const found = named(shapes, place, before: [])
  var seen: Set<Text> = Set([])
  var all = before
  for node in found {
    if node.what is AShape(label) {
      if seen.contains(label) { bug "two parts of the drawing {of} are called {label}" }
      seen = seen.add(label)
    }
    all = all.add(node)
  }
  all
}
recursive fn named(shapes: List<Shape>, place: Text, before: List<Node>) -> List<Node> ends "At a shape with none inside." {
  var all = before
  for shape in shapes {
    match shape {
      Painted(shapes) => all = named(shapes, place, before: all)
      Part(label, shapes) => {
        all = all.add(Node(place: "{place}/{label}", what: AShape(label, press: None), look: [], inside: []))
        all = named(shapes, place, before: all)
      }
      Spot(label, press, shapes) => {
        all = all.add(Node(place: "{place}/{label}", what: AShape(label, press: Some(press)), look: [], inside: []))
        all = named(shapes, place, before: all)
      }
      _ => {}
    }
  }
  all
}

fn contrast(one: Int, other: Int) -> Int native "contrast"
recursive fn colors(paint: Paint, theme: Theme, dark: Bool) -> List<Int> ends "At a Tint, which each color of a theme is." {
  match paint {
    Tint(light, dark: other) => [if dark { other } else { light }]
    Blend(from, end) => {
      var all = colors(paint: from, theme, dark)
      for color in colors(paint: end, theme, dark) { all = all.add(color) }
      all
    }
    Paper => colors(paint: theme.paper, theme, dark)
    Panel => colors(paint: theme.panel, theme, dark)
    Well => colors(paint: theme.well, theme, dark)
    Accent => colors(paint: theme.accent, theme, dark)
    Alert => colors(paint: theme.alert, theme, dark)
    Ink => colors(paint: theme.ink, theme, dark)
    Soft => colors(paint: theme.soft, theme, dark)
  }
}
type Paints {
  ink: Int
  fill: Int
  apart: Int
}
fn nearest(ink: Paint, fill: Paint, theme: Theme, dark: Bool) -> Paints {
  var worst = Paints(ink: 0, fill: 0, apart: 2100)
  for one in colors(paint: ink, theme, dark) {
    for other in colors(paint: fill, theme, dark) {
      const apart = contrast(one, other)
      if apart < worst.apart { worst = Paints(ink: one, fill: other, apart) }
    }
  }
  worst
}
export fn Paint.stands_out(other: Paint) -> Bool {
  const theme = standard_theme()
  nearest(ink: self, fill: other, theme, dark: false).apart >= 450 and nearest(ink: self, fill: other, theme, dark: true).apart >= 450
}
fn is_tint(paint: Paint) -> Bool { paint is Tint }
fn tints_apart(ink: Paint, fill: Paint) -> Bool {
  if ink is Tint(light, dark) {
    if fill is Tint(light: under, dark: under_dark) { return contrast(one: light, other: under) >= 450 and contrast(one: dark, other: under_dark) >= 450 }
  }
  false
}
fn hex(color: Int) -> Text {
  const digits = "0123456789ABCDEF".characters
  var words = ""
  var rest = color
  for _ in 1 to 6 {
    const digit = digits[rest.bit_and(15)] else "0"
    words = "{digit}{words}"
    rest = rest.shift_right(4)
  }
  "0x{words}"
}
fn too_near(pair: Paints, large: Bool, dark: Bool) -> Option<Text> {
  const least = if large { 300 } else { 450 }
  if pair.apart >= least { return None }
  const mode = if dark { "dark" } else { "light" }
  Some("in {mode}: {hex(pair.ink)} on {hex(pair.fill)} is {pair.apart * 0.01} to 1, and they need {least * 0.01}")
}
fn ink_on(fill: Paint, theme: Theme, dark: Bool) -> Paint {
  const ink = nearest(ink: Ink, fill, theme, dark)
  if nearest(ink: Paper, fill, theme, dark).apart > ink.apart { Paper } else { Ink }
}

type Behind {
  light: Option<Paint>
  dark: Option<Paint>
}
fn words_on(what: Element) -> Option<Text> {
  match what {
    AWords(words) => Some(words)
    AProse(parts) => Some(prose(parts))
    AReadout(label) => Some(label)
    APicker(label) => Some(label)
    AButton(label) => Some(label)
    AToggle(label) => Some(label)
    AField(label) => Some(label)
    AProgress(label) => Some(label)
    ASlider(label) => Some(label)
    AChoice(label) => Some(label)
    ADayField(label) => Some(label)
    APage(title) => Some(title)
    ASheet(title) => Some(title)
    AMenu(label) => Some(label)
    AHint(words) => Some(words)
    _ => None
  }
}
fn fill_behind(look: Worn, before: Option<Paint>) -> Option<Paint> {
  if look.fill is Some(_) { look.fill } else if look.blurred { None } else { before }
}
fn unread(look: Worn, fill: Option<Paint>, words: Text, theme: Theme, dark: Bool) -> Option<Text> {
  const under = fill else return None
  const pair = nearest(ink: look.ink else ink_on(fill: under, theme, dark), fill: under, theme, dark)
  match too_near(pair, large: look.large, dark) {
    Some(why) => Some("the words \"{words}\" cannot be read well {why}")
    None => None
  }
}
recursive fn unreadable(nodes: List<Node>, about: Around, behind: Behind, stacked: Bool) -> Option<Text> ends "At what holds nothing." {
  var under = behind
  for node in flat(nodes, before: []) {
    const light = dressed(node, about, dark: false)
    if light.hidden { continue }
    const dark = dressed(node, about, dark: true)
    if light.placed and not stacked {
      const named = words_on(node.what) else "an element with no words"
      return Some("a look with Placed works only on what stands directly in a Stack, and this stands somewhere else: {named}")
    }
    const on = if node.what is APopup { Behind(light: Some(Panel), dark: Some(Panel)) } else { under }
    const within = Behind(light: fill_behind(look: light, before: on.light), dark: fill_behind(look: dark, before: on.dark))
    if words_on(node.what) is Some(words) {
      const why = unread(look: light, fill: within.light, words, theme: about.theme, dark: false)
      if why is Some(_) { return why }
      const why_dark = unread(look: dark, fill: within.dark, words, theme: about.theme, dark: true)
      if why_dark is Some(_) { return why_dark }
    }
    const inner = about.copy(width: list_width(node, about) else light.width else about.width)
    if node.what is AGrid(columns) {
      for cell in cells(nodes: node.inside, columns, about: inner) {
        const why = unreadable(nodes: [cell.node], about: inner.copy(width: cell.width), behind: within, stacked: false)
        if why is Some(_) { return why }
      }
    } else {
      const lies_on = if list_of(node, about, dark: false) is Some(list) {
        const at_night = list_of(node, about, dark: true) else list
        Behind(light: fill_behind(look: list, before: Some(Panel)), dark: fill_behind(look: at_night, before: Some(Panel)))
      } else { within }
      const why = unreadable(nodes: node.inside, about: inner, behind: lies_on, stacked: node.what is AStack)
      if why is Some(_) { return why }
    }
    if stacked {
      match node.what {
        APicture | AVideo | ADrawing | AFrame => under = Behind(light: None, dark: None)
        _ => if not light.sized { under = within }
      }
    }
  }
  None
}
fn must_read(nodes: List<Node>, about: Around) {
  if unreadable(nodes, about, behind: Behind(light: Some(Paper), dark: Some(Paper)), stacked: false) is Some(why) { end_with(why) }
}

fn ties_hold(nodes: List<Node>) {
  const all = everything(nodes, before: [])
  var moving: Set<Text> = Set([])
  for node in all {
    const name = match node.what {
      AScroll(label) => label
      ADrag(label) => Some(label)
      APage(title) => Some(title)
      _ => None
    }
    if name is Some(own) { moving = moving.add(own) }
  }
  for node in all {
    for to in tied_to(look: node.look, before: []) {
      if not moving.contains(to) { end_with("a look is Tied to {to}, and no Scroll, Drag or Page shown is called that") }
    }
  }
}
recursive fn tied_to(look: List<Trait>, before: List<Text>) -> List<Text> ends "At a look with no look inside." {
  var all = before
  for trait in look {
    if trait is Tied(to) { all = all.add(to) }
    if variant(trait) is Some(inner) { all = tied_to(look: inner.look, before: all) }
  }
  all
}

type Variant {
  name: Text
  look: List<Trait>
}
fn variant(trait: Trait) -> Option<Variant> {
  match trait {
    Like(look) => Some(Variant(name: "", look))
    Pressed(look) => Some(Variant(name: "Pressed", look))
    Hovered(look) => Some(Variant(name: "Hovered", look))
    Focused(look) => Some(Variant(name: "Focused", look))
    Disabled(look) => Some(Variant(name: "Disabled", look))
    Selected(look) => Some(Variant(name: "Selected", look))
    Dark(look) => Some(Variant(name: "Dark", look))
    Narrow(look) => Some(Variant(name: "Narrow", look))
    Roomy(look) => Some(Variant(name: "Roomy", look))
    InTerminal(look) => Some(Variant(name: "InTerminal", look))
    InWindow(look) => Some(Variant(name: "InWindow", look))
    Tied(look) => Some(Variant(name: "Tied", look))
    _ => None
  }
}
recursive fn variants(look: List<Trait>, before: List<Text>) -> List<Text> ends "At a look with no look inside." {
  var all = before
  for trait in look {
    if variant(trait) is Some(inner) {
      if not ["", "Dark"].contains(inner.name) and not all.contains(inner.name) { all = all.add(inner.name) }
      all = variants(look: inner.look, before: all)
    }
  }
  all
}
fn has_role(paint: Paint) -> Bool {
  match paint {
    Tint => false
    Blend(from, end) => not is_tint(from) or not is_tint(end)
    _ => true
  }
}
fn look_reads(look: List<Trait>, own_theme: Bool) {
  const names = variants(look, before: [])
  const theme = standard_theme()
  for mix in 0 until 2.power(names.count) {
    var holds: List<Text> = []
    for at, name in names {
      if mix.shift_right(at).bit_and(1) == 1 { holds = holds.add(name) }
    }
    if holds.contains("Narrow") and holds.contains("Roomy") { continue }
    const both = names.contains("InTerminal") and names.contains("InWindow")
    if both and holds.contains("InTerminal") == holds.contains("InWindow") { continue }
    const mixed = holds.join(" and ")
    const said = if holds.is_empty() { "" } else { "while {mixed}, " }
    for dark in [false, true] {
      const now = worn(look, holds: if dark { holds.add("Dark") } else { holds }, before: bare())
      const ink = now.ink else continue
      const fill = now.fill else continue
      if own_theme and (has_role(ink) or has_role(fill)) { continue }
      if too_near(pair: nearest(ink, fill, theme, dark), large: now.large, dark) is Some(why) { end_with("words in this look cannot be read well {said}{why}") }
    }
  }
}

fn lines_of(nodes: List<Node>, typing: Map<Text, Typing>) -> List<Text> {
  var lines: List<Text> = []
  for node in nodes {
    const line: Option<Text> = match node.what {
      Keeper | Room | AShortcut | ATabs => None
      AProse(parts) => Some(prose(parts))
      APicker(label) => Some(label)
      AWords(words) => Some(words)
      AReadout(label, words) => Some(said(label, value: words))
      AButton(label) => Some(label)
      AToggle(label, on) => Some(said(label, value: if on { "on" } else { "off" }))
      AField(label, text, kind) => {
        const own = match typing[node.place] {
          Some(typed) => typed.own
          None => text
        }
        Some(said(label, value: if kind is Secret and own != "" { "hidden" } else { own }))
      }
      AChoice(label, chosen) => Some(said(label, value: chosen))
      ADayField(label, day) => Some(said(label, value: day_words(day)))
      APage(title) => Some(title)
      ATile(label, selected) => match selected {
        Some(chosen) => Some(said(label, value: if chosen { "on" } else { "off" }))
        None => Some(label)
      }
      ASlider(label, value) => Some(said(label, value: "{value}"))
      APicture(label) => Some(label)
      ASheet(title) => Some(title)
      AMenu(label) => Some(label)
      AFeed(label) => Some(label)
      AProgress(label, part) => match part {
        Some(far) => Some(said(label, value: "{percent(far)}%"))
        None => Some(label)
      }
      AHint(words) => Some(words)
      ADrawing(label) => Some(label)
      AShape(label) => Some(label)
      ADrag(label) => Some(label)
      ALanding(label) => Some(label)
      AVideo(label, playing) => Some(said(label, value: if playing { "playing" } else { "stopped" }))
      AFrame(label) => Some(label)
      AScroll(label) => label
      AGrid | AStack | ASound | APopup => None
    }
    if line is Some(words) { lines = lines.add(words) }
    if node.what is ATabs(tabs) {
      for tab in tabs {
        const one = tab_of(tab)
        lines = lines.add(if one.selected { said(label: one.label, value: "chosen") } else { one.label })
      }
    }
    if node.what is AProse(parts) {
      for part in parts {
        if part is Link(words) { lines = lines.add(words) }
      }
    }
  }
  lines
}
fn prose(parts: List<Wording>) -> Text {
  parts.map(fn(part) {
    match part {
      Plain(words) => words
      Styled(words) => words
      Link(words) => words
    }
  }).join("")
}
type Flap {
  label: Text
  selected: Bool
  picture: Option<Source>
}
fn tab_of(tab: Tab) -> Flap {
  match tab {
    Tab(label, selected) => Flap(label, selected, picture: None)
    Pictured(label, selected, picture) => Flap(label, selected, picture: Some(picture))
  }
}
fn tab_press(tab: Tab) -> Action {
  match tab {
    Tab(press) => press
    Pictured(press) => press
  }
}
fn tab_at(tabs: List<Tab>, part: Text) -> Option<Action> {
  for at, tab in tabs {
    if "{at}" == part { return Some(tab_press(tab)) }
  }
  None
}
fn day_words(day: Option<Date>) -> Text {
  match day {
    Some(date) => date.to_text()
    None => ""
  }
}
fn one_is_chosen(nodes: List<Node>) {
  for node in nodes {
    match node.what {
      AChoice(label, options, chosen) => {
        if not options.contains(chosen) {
          const all = options.join(", ")
          bug "{label} holds \"{chosen}\", which is none of its options: {all}"
        }
      }
      ATabs(tabs) => {
        const flaps = tabs.map(tab_of)
        const chosen = flaps.filter(fn(flap) { flap.selected })
        if chosen.count == 1 { continue }
        const all = (if chosen.is_empty() { flaps } else { chosen }).map(fn(flap) { flap.label }).join(", ")
        if chosen.is_empty() { bug "none of these tabs is selected, and one always is: {all}" }
        bug "these tabs are all selected, and one is at a time: {all}"
      }
      _ => {}
    }
  }
}
fn percent(part: Decimal) -> Decimal { (part.within(low: 0, high: 1) * 100).round(0) }
fn said(label: Text, value: Text) -> Text { if value == "" { "{label}:" } else { "{label}: {value}" } }

fn labels(nodes: List<Node>) -> List<Text> {
  var all: List<Text> = []
  for node in nodes {
    const label = match node.what {
      AButton(label) => Some(label)
      APicker(label) => Some(label)
      AShortcut(label) => Some(label)
      AToggle(label) => Some(label)
      AField(label) => Some(label)
      ATile(label) => Some(label)
      ASlider(label) => Some(label)
      AChoice(label) => Some(label)
      ADayField(label) => Some(label)
      AShape(label, press: Some(_)) => Some(label)
      ADrag(label) => Some(label)
      ALanding(label) => Some(label)
      AVideo(label) => Some(label)
      AFrame(label) => Some(label)
      _ => None
    }
    if label is Some(words) { all = all.add(words) }
    if node.what is ATabs(tabs) {
      for tab in tabs { all = all.add(tab_of(tab).label) }
    }
    if node.what is AProse(parts) {
      for part in parts {
        if part is Link(words) { all = all.add(words) }
      }
    }
  }
  all
}
fn one<T>(found: List<T>, nodes: List<Node>, none: Text, many: Text) -> T {
  const all = labels(nodes).join(", ")
  const has = if all == "" { "The screen has nothing to press or fill in" } else { "The screen has: {all}" }
  if found.count > 1 { return astray("{found.count} {many}. {has}") }
  found[0] else astray("{none}. {has}")
}
fn astray<T>(why: Text) -> T native "astray"
fn end_with(why: Text) native "astray_words"

fn to_press(nodes: List<Node>, label: Text) -> Action {
  var found: List<Action> = []
  for node in nodes {
    match node.what {
      AButton(label: own, press) if own == label => { found = found.add(press) }
      AToggle(label: own, press) if own == label => { found = found.add(press) }
      AShortcut(label: own, press) if own == label => { found = found.add(press) }
      AProse(parts) => {
        for part in parts {
          if part is Link(words, press) and words == label { found = found.add(press) }
        }
      }
      ATabs(tabs) => {
        for tab in tabs {
          if tab_of(tab).label == label { found = found.add(tab_press(tab)) }
        }
      }
      ATile(label: own, press) if own == label => { found = found.add(press) }
      AShape(label: own, press: Some(press)) if own == label => { found = found.add(press) }
      _ => {}
    }
  }
  one(found, nodes, none: "nothing here called {label} can be pressed", many: "things here called {label} can be pressed")
}
fn to_go_back(nodes: List<Node>) -> Action {
  var found: List<Action> = []
  for node in nodes {
    match node.what {
      APage(back: Some(press)) => { found = [press] }
      ASheet(close: Some(press)) => { found = [press] }
      APopup(close) => { found = [close] }
      _ => {}
    }
  }
  one(found, nodes, none: "nothing here can go back", many: "")
}
type Slot {
  place: Text
  text: Text
  change: Option<fn(Text) -> Action>
  done: Option<fn(Text) -> Action>
  enter: Option<Action>
}
fn boxes(nodes: List<Node>, wanted: fn(place: Text, label: Text) -> Bool) -> List<Slot> {
  var found: List<Slot> = []
  for node in nodes {
    if node.what is AField(label, text, change, done, enter) {
      if wanted(place: node.place, label) { found = found.add(Slot(place: node.place, text, change, done, enter)) }
    }
  }
  found
}

fn the_box(nodes: List<Node>, label: Text) -> Slot {
  one(found: boxes(nodes, wanted: fn(place, name) { name == label }), nodes, none: "no field here is called {label}", many: "fields here are called {label}")
}

fn to_slide(nodes: List<Node>, label: Text, value: Decimal) -> Action {
  var found: List<Action> = []
  for node in nodes {
    if node.what is ASlider(label: own, least, most, change) {
      if own == label {
        if value < least or value > most { return astray("{label} goes from {least} to {most}, and {value} is outside it") }
        found = found.add(change(value))
      }
    }
  }
  one(found, nodes, none: "no slider here is called {label}", many: "sliders here are called {label}")
}
fn to_pick(nodes: List<Node>, label: Text, option: Text) -> Action {
  var found: List<Action> = []
  for node in nodes {
    if node.what is AChoice(label: own, options, change) and own == label {
      if not options.contains(option) {
        const all = options.join(", ")
        return astray("{label} has no option called {option}. It has: {all}")
      }
      found = found.add(change(option))
    }
  }
  one(found, nodes, none: "no choice here is called {label}", many: "choices here are called {label}")
}
fn day_given(nodes: List<Node>, label: Text, text: Text) -> Option<Action> {
  const fields = nodes.filter(fn(node) { if node.what is ADayField(label: own) { own == label } else { false } })
  if fields.is_empty() { return None }
  const field = one(found: fields, nodes, none: "", many: "fields here are called {label}")
  if field.what is ADayField(change) {
    const day = scan_date(text) else return astray("{label} takes a day such as 2026-12-26, and \"{text}\" is not one")
    return Some(change(day))
  }
  None
}
fn to_let_go(nodes: List<Node>, label: Text, drop: Drop) -> Action {
  var landings: List<Text> = []
  var found: List<Action> = []
  for node in nodes {
    match node.what {
      ALanding(label: own) => { landings = landings.add(own) }
      ADrag(label: own, drop: give) if own == label => { found = found.add(give(drop)) }
      _ => {}
    }
  }
  if drop.onto is Some(onto) {
    if not landings.contains(onto) { return astray("there is no landing here called {onto}") }
  }
  one(found, nodes, none: "nothing here called {label} can be dragged", many: "things here called {label} can be dragged")
}
fn to_tell(nodes: List<Node>, label: Text, event: Played) -> Action {
  var found: List<Action> = []
  for node in nodes {
    match node.what {
      AVideo(label: own, tell) if own == label => { found = found.add(tell(event)) }
      _ => {}
    }
  }
  one(found, nodes, none: "no video here is called {label}", many: "videos here are called {label}")
}
fn to_give(nodes: List<Node>, label: Text, files: List<Given>) -> Action {
  var found: List<Action> = []
  for node in nodes {
    match node.what {
      ALanding(label: own, given: Some(hand)) if own == label => { found = found.add(hand(files)) }
      APicker(label: own, given: hand) if own == label => { found = found.add(hand(files)) }
      _ => {}
    }
  }
  one(found, nodes, none: "nothing here called {label} takes files", many: "things here called {label} take files")
}
fn to_hear(nodes: List<Node>, label: Text, input: Text, value: Text) -> Action {
  var found: List<Action> = []
  for node in nodes {
    if node.what is AFrame(label: own, inputs) and own == label { found = found.add(match hearing(inputs, input, value) {
      Fits(does) => does
      Misfits(why) => return astray("{label} cannot take this. {why}")
    }) }
  }
  one(found, nodes, none: "no view here that a file draws is called {label}", many: "views here that a file draws are called {label}")
}
fn hearing(inputs: List<Input>, input: Text, value: Text) -> Hearing {
  for one in inputs {
    if one is Hears(name, take) and name == input {
      return match take(value) {
        Misfits(why) => Misfits("{input} was given what does not fit its type. {why}")
        fits => fits
      }
    }
  }
  Misfits("it has no function called {input}")
}
fn to_tick(nodes: List<Node>, tick: Tick) -> List<Action> {
  var found: List<Action> = []
  for node in nodes {
    if node.what is ADrawing(frame: Some(give)) { found = found.add(give(tick)) }
  }
  found
}

type Standing<S, J> {
  now: S
  nodes: List<Node>
  seen: List<Node>
  typing: Map<Text, Typing>
  notice: Option<Text>
  wanted: List<J>
  running: List<Job<J>>
}

type Crew native
fn new_crew() -> Crew native "new_crew"
fn close_crew(crew: Crew) native "close_now"
fn Crew.begin(at: Int, do: fn(Int)) -> Int native "crew_begin"
fn Crew.only(numbers: List<Int>) native "crew_only"
fn Crew.next() -> Bool native "crew_next"
fn Crew.from() -> Int native "crew_from"
fn Crew.asked() -> Option<Action> native "crew_asked"
fn Crew.line(terminal: Terminal) -> Option<Text> native "crew_line"
fn Crew.watch(screen: Screen) native "crew_watch"
fn Crew.listen(terminal: Terminal) native "crew_listen"
fn Crew.answer(number: Int, asked: Action) native "crew_answer bbo"
fn Crew.tell(number: Int, asked: Action) native "crew_tell bbo"

type Job<J> {
  number: Int
  what: J
}

fn kept_up<J: Equal>(crew: Crew, before: List<Job<J>>, wanted: List<J>, work: fn(job: J, tell: fn(Action)) -> Action) -> List<Job<J>> {
  var all: List<Job<J>> = []
  for what in wanted {
    if all.filter(fn(job) { job.what == what }).is_empty() {
      all = all.add(before.filter(fn(job) { job.what == what }).first() else Job(number: 0, what))
    }
  }
  crew.only(all.map(fn(job) { job.number }))
  for at, job in all {
    if job.number == 0 {
      const number = crew.begin(at, do: fn(number) {
        crew.answer(number, asked: work(job: job.what, tell: fn(asked) { crew.tell(number, asked) }))
      })
      all[at] = Job(number, what: job.what)
    }
  }
  all
}

fn is_wanted<J>(crew: Crew, running: List<Job<J>>) -> Bool {
  const from = crew.from()
  not running.filter(fn(job) { job.number == from }).is_empty()
}

fn rested<S, J>(crew: Crew, before: Standing<S, J>, go: fn(stage: Standing<S, J>, asked: Option<Action>) -> Standing<S, J>) -> Standing<S, J> {
  var stage = before
  while crew.next() {
    const asked = crew.asked()
    if asked is Some(_) and is_wanted(crew, running: stage.running) { stage = go(stage, asked) }
  }
  stage
}

fn no_jobs<S>() -> fn(S) -> List<Int> { fn(_) { [] } }
fn no_work(job: Int, tell: fn(Action)) -> Action { astray("there is no work") }
fn plain_work<J>(work: fn(J) -> Action) -> fn(job: J, tell: fn(Action)) -> Action { fn(what, _) { work(what) } }

type Turned<S, J> {
  now: S
  wanted: List<J>
}

fn run_lines<S, J: Equal, D, E, F>(terminal: Terminal, read: fn(Text) -> Action fails D, show: fn(S) -> Text, start: S, act: fn(now: S, what: Action) -> S fails E, save: fn(S) fails F, jobs: fn(S) -> List<J>, work: fn(job: J, tell: fn(Action)) -> Action) {
  with crew = new_crew() {
    var now = start
    var running = kept_up(crew, before: [], wanted: jobs(now), work)
    crew.listen(terminal)
    while true {
      const asked = if crew.next() { crew.asked() } else { None }
      const from = asked
      var what = asked
      if from is Some(_) {
        if not is_wanted(crew, running) { continue }
      } else {
        const line = crew.line(terminal) else break
        if line == "" { continue }
        what = attempted(what: Reading, do: fn() { try read(line) })
      }
      const before = now
      const next = what
      var after: Option<Turned<S, J>> = None
      if next is Some(what_now) {
        after = attempted(what: Doing, do: fn() {
          const then = try act(now: before, what: what_now)
          const wanted = jobs(then)
          try save(then)
          Turned(now: then, wanted)
        })
      }
      if after is Some(turned) {
        now = turned.now
        running = kept_up(crew, before: running, wanted: turned.wanted, work)
        terminal.print(show(now))
      } else if attempt_words() is Some(words) {
        terminal.print(words)
      }
    }
  }
}

fn mock_screen(steps: List<Step> = [], width: Int = 800, room: Size = Size(wide: 300, tall: 150), terminal: Bool = false) -> Screen native "mock_screen obob"
fn screen_terminal(screen: Screen) -> Bool native "screen_terminal"
fn screen_width(screen: Screen) -> Int native "screen_width"
fn screen_room(screen: Screen) -> Option<Size> native "screen_room"
fn screen_next(screen: Screen) -> List<Step> native "screen_next"
fn screen_live(screen: Screen) -> Bool native "screen_live"
fn screen_shows(screen: Screen, lines: List<Text>) native "screen_shows bo"
fn screen_keeps(screen: Screen, nodes: List<Node>, notice: Text, theme: Theme) native "screen_keeps booo"
fn screen_nodes(screen: Screen) -> List<Node> native "screen_nodes"
fn screen_notice(screen: Screen) -> Text native "screen_notice"
fn screen_theme(screen: Screen) -> Theme native "screen_theme"
fn Screen.read() -> List<Text> native "screen_read"
fn Screen.drawn(columns: Int = 80, rows: Int = 24) -> List<Text> {
  const notice = screen_notice(self)
  drawn_as(nodes: screen_nodes(self), notice: if notice == "" { None } else { Some(notice) }, theme: screen_theme(self), columns, rows)
}

type Attempt = Reading | Doing | Showing
fn attempted<R, E>(what: Attempt, do: fn() -> R fails E) -> Option<R> native "attempted"
fn attempt_words() -> Option<Text> native "attempt_words"

fn no_save<S>() -> fn(S) { fn(now) {} }

fn run_screen<S, J: Equal, E, F>(screen: Screen, show: fn(S) -> View, start: S, act: fn(now: S, what: Action) -> S fails E, save: fn(S) fails F, jobs: fn(S) -> List<J>, work: fn(job: J, tell: fn(Action)) -> Action, name: Text, theme: Theme, net: Option<Network>, opened: Option<fn(Text) -> Action>, record: Option<fn(Did)>) {
  const about = Around(width: screen_width(screen), room: screen_room(screen) else Size(wide: 300, tall: 150), theme, terminal: screen_terminal(screen))
  with crew = new_crew() {
    if is_mock(screen) {
      run_steps(screen, about, crew, show, start, act, save, jobs, work, opened, record)
    } else if in_lines() {
      run_read(about: about.copy(terminal: true), crew, show, start, act, save, jobs, work, record)
    } else {
      run_page(name, net, about, crew, show, start, act, save, jobs, work, opened, record)
    }
  }
}

type Stood {
  across: Int
  down: Int
}
type Note {
  program: Text
  now: Option<Text>
  kept: Option<Text>
  typing: Map<Text, Typing>
  spots: Map<Text, Stood>
}
fn program_print() -> Text native "program_print"
fn note_words<T>(value: T) -> Option<Text> native "note_words b"
fn note_value<T>(words: Text) -> Option<T> native "note_value b"
fn take_note() -> Option<Text> native "take_note"
fn put_note(words: Text) native "put_note b"

fn noted<S, J>(stage: Standing<S, J>, spots: Map<Text, Stood>) -> Text {
  const now = note_words(stage.now)
  const kept = note_words(memories(nodes: stage.nodes, before: [:]))
  Json.write(Note(program: program_print(), now, kept, typing: stage.typing, spots))
}
fn note_in(words: Text) -> Option<Note> {
  const note: Note = match Json.read(words) {
    all => all
    BadJson => return None
  }
  if note.program == program_print() { Some(note) } else { None }
}

type Begun<S, J> {
  stage: Standing<S, J>
  spots: Map<Text, Stood>
}
fn begun<S, J: Equal>(note: Option<Note>, crew: Crew, memo: Memo, show: fn(S) -> View, start: S, jobs: fn(S) -> List<J>, work: fn(job: J, tell: fn(Action)) -> Action, seen: fn(List<Node>) -> List<Node>) -> Begun<S, J> {
  var now = start
  var kept: Map<Text, Memory> = [:]
  var typing: Map<Text, Typing> = [:]
  var spots: Map<Text, Stood> = [:]
  if note is Some(known) {
    const before: Option<S> = match known.now {
      Some(words) => note_value(words)
      None => Some(start)
    }
    if before is Some(there) {
      now = there
      typing = known.typing
      spots = known.spots
      if known.kept is Some(words) and note_value(words) is Some(memories) { kept = memories }
    }
  }
  const wanted = jobs(now)
  const nodes = nodes_of(shows: show(now), kept, memo, changed: [])
  const everywhere = everything(nodes, before: [])
  shortcuts_differ(everywhere)
  one_is_chosen(everywhere)
  const all = seen(nodes)
  Begun(stage: Standing(now, nodes, seen: all, typing: typed_anew(nodes: all, typing), notice: None, wanted, running: kept_up(crew, before: [], wanted, work)), spots)
}

fn run_steps<S, J: Equal, E, F>(screen: Screen, about: Around, crew: Crew, show: fn(S) -> View, start: S, act: fn(now: S, what: Action) -> S fails E, save: fn(S) fails F, jobs: fn(S) -> List<J>, work: fn(job: J, tell: fn(Action)) -> Action, opened: Option<fn(Text) -> Action>, record: Option<fn(Did)>) {
  const memo = new_memo()
  const go = fn(stage: Standing<S, J>, asked: Option<Action>) {
    const after = stepped(stage, asked, seen: fn(nodes) { visible(nodes, about, before: []) }, memo, show, act, save, jobs, record)
    if screen_live(screen) { screen_shows(screen, lines: shown_lines(after)) }
    after.copy(running: kept_up(crew, before: after.running, wanted: after.wanted, work))
  }
  crew.watch(screen)
  const see = fn(nodes: List<Node>) { visible(nodes, about, before: []) }
  var stage = begun(note: None, crew, memo, show, start, jobs, work, seen: see).stage
  var place = ""
  var held: Set<Key> = Set([])
  while true {
    if screen_live(screen) { keep_shown(screen, stage, theme: about.theme) }
    stage = rested(crew, before: stage, go)
    must_read(nodes: stage.nodes, about)
    ties_hold(stage.nodes)
    const step = screen_next(screen).first() else break
    const seen = stage.seen
    const day: Option<Action> = if step is Type(into, text) { day_given(nodes: seen, label: into, text) } else { None }
    const box: Option<Slot> = match step {
      Type if day is Some(_) => None
      Type(into) => Some(the_box(nodes: seen, label: into))
      Enter(label) => Some(the_box(nodes: seen, label))
      _ => None
    }
    const next = match box {
      Some(found) => found.place
      None => ""
    }
    if place != "" and place != next { stage = finished(stage, place, go) }
    place = next
    match step {
      Press(label) => { stage = go(stage, asked: Some(to_press(nodes: stage.seen, label))) }
      Back => { stage = go(stage, asked: Some(to_go_back(stage.seen))) }
      Type(text) => { stage = if day is Some(_) { go(stage, asked: day) } else { letters(stage, place, text, go) } }
      Pick(label, option) => { stage = go(stage, asked: Some(to_pick(nodes: stage.seen, label, option))) }
      Enter => {
        stage = finished(stage, place, go)
        const enter = match box_at(nodes: stage.seen, place) {
          Some(found) => found.enter
          None => None
        }
        stage = go(stage, asked: enter)
      }
      Slide(label, value) => { stage = go(stage, asked: Some(to_slide(nodes: stage.seen, label, value))) }
      LetGo(label, across, down, onto) => {
        const drop = Drop(across, down, speed_across: 0, speed_down: 0, onto)
        stage = go(stage, asked: Some(to_let_go(nodes: stage.seen, label, drop)))
      }
      Give(label, files) => { stage = go(stage, asked: Some(to_give(nodes: stage.seen, label, files))) }
      Open(address) => {
        const lead = opened else return astray("screen.run was given no opened, so no address leads into this program")
        stage = go(stage, asked: Some(lead(address)))
      }
      Tell(label, event) => { stage = go(stage, asked: Some(to_tell(nodes: stage.seen, label, event))) }
      Hears(label, input, value) => { stage = go(stage, asked: Some(to_hear(nodes: stage.seen, label, input, value))) }
      Say => { stage = astray("a line is typed in a terminal, and this is a screen") }
      Wait => { stage = astray("only a program that main.start gave can wait") }
      SetAside => {
        const words = if has_secret(nodes: stage.seen) { "" } else { noted(stage, spots: [:]) }
        memo.forget()
        stage = begun(note: note_in(words), crew, memo, show, start, jobs, work, seen: see).stage
      }
      Frames(count, held: keys) => {
        const before = held
        held = keys
        for at in 1 to count {
          var pressed: List<Key> = []
          if at == 1 {
            for key in keys {
              if not before.contains(key) { pressed = pressed.add(key) }
            }
          }
          const asked = to_tick(nodes: stage.seen, tick: Tick(passed: Duration(0.016666666666666667), held: keys, pressed, pointer: None))
          if at > 1 and asked.is_empty() { break }
          stage = go(stage, asked: Some(one(found: asked, nodes: stage.seen, none: "nothing here takes frames", many: "drawings here take frames")))
        }
      }
    }
  }
  keep_shown(screen, stage, theme: about.theme)
}

type Can =
  Nothing
  | Presses(press: Action)
  | Types(offers: List<Text>, enter: Option<Action>)
  | Slides(least: Decimal, most: Decimal, change: fn(Decimal) -> Action)
  | Chooses(options: List<Text>, change: fn(Text) -> Action)
  | Dates(change: fn(Date) -> Action)
  | Hands(given: fn(List<Given>) -> Action)
  | Drops(drop: fn(Drop) -> Action)
type ReadLine {
  key: Text
  place: Text
  words: Text
  can: Can
}
fn in_lines() -> Bool native "in_lines"
fn in_rows() -> Bool native "in_rows"
fn has_bar() -> Bool native "has_bar"
fn has_controls() -> Bool native "has_controls"
fn all_typed() -> Terminal native "all_typed"
fn with_marks(text: Text) -> Text native "with_marks b"
fn file_bytes(path: Text) -> Option<Bytes> native "file_bytes b"
fn file_kind(path: Text) -> Text native "file_kind b"
fn file_name(path: Text) -> Text { path.split("/").last() else path }

fn can_at(what: Element, at: Int) -> Can {
  match what {
    AButton(press) => Presses(press)
    AToggle(press) => Presses(press)
    ATile(press) => Presses(press)
    AShape(press: Some(press)) => Presses(press)
    AProse(parts) => {
      var links: List<Action> = []
      for part in parts {
        if part is Link(press) { links = links.add(press) }
      }
      if at == 0 { Nothing } else if links[at - 1] is Some(press) { Presses(press) } else { Nothing }
    }
    AField(offers, enter) => Types(offers, enter)
    ASlider(least, most, change) => Slides(least, most, change)
    ATabs(tabs) => if tab_at(tabs, part: "{at}") is Some(press) { Presses(press) } else { Nothing }
    AChoice(options, change) => Chooses(options, change)
    ADayField(change) => Dates(change)
    APicker(given) => Hands(given)
    ALanding(given: Some(given)) => Hands(given)
    ADrag(drop) => Drops(drop)
    _ => Nothing
  }
}
fn readings<S, J>(stage: Standing<S, J>) -> List<ReadLine> {
  var all: List<ReadLine> = []
  if stage.notice is Some(words) { all = all.add(ReadLine(key: "", place: "", words, can: Nothing)) }
  const buttons = stage.seen.map(fn(node) { if node.what is AButton(label) { label } else { "" } })
  for node in stage.seen {
    const place = node.place
    for at, words in lines_of(nodes: [node], typing: stage.typing) { all = all.add(ReadLine(key: "{place} {at}", place, words, can: can_at(what: node.what, at))) }
    const more = match node.what {
      APage(back: Some(press)) => Some(ReadLine(key: "{place} back", place, words: "Back", can: Presses(press)))
      ASheet(close: Some(press)) => Some(ReadLine(key: "{place} close", place, words: "Close", can: Presses(press)))
      APopup(close) => Some(ReadLine(key: "{place} close", place, words: "Close", can: Presses(close)))
      AShortcut(label, press) => if buttons.contains(label) { None } else { Some(ReadLine(key: "{place} keys", place, words: label, can: Presses(press))) }
      _ => None
    }
    if more is Some(line) { all = all.add(line) }
  }
  all
}
fn asks(line: ReadLine) -> Text {
  match line.can {
    Nothing | Presses => ""
    Types(offers) => if offers.is_empty() { "Type the words, or nothing to empty it." } else {
      const some = offers.join(", ")
      "Type the words, or nothing to empty it. It offers {some}."
    }
    Slides(least, most) => "Type a number from {least} to {most}."
    Chooses(options) => {
      const all = options.join(", ")
      "Type one of these: {all}."
    }
    Dates => "Type a day, such as 2026-12-26."
    Hands => "Type where the file is."
    Drops => "Type the name of what to let it go on."
  }
}
fn run_read<S, J: Equal, E, F>(about: Around, crew: Crew, show: fn(S) -> View, start: S, act: fn(now: S, what: Action) -> S fails E, save: fn(S) fails F, jobs: fn(S) -> List<J>, work: fn(job: J, tell: fn(Action)) -> Action, record: Option<fn(Did)>) {
  const terminal = all_typed()
  const memo = new_memo()
  const go = fn(stage: Standing<S, J>, asked: Option<Action>) {
    const after = stepped(stage, asked, seen: fn(nodes) { visible(nodes, about, before: []) }, memo, show, act, save, jobs, record)
    after.copy(running: kept_up(crew, before: after.running, wanted: after.wanted, work))
  }
  const see = fn(nodes: List<Node>) { visible(nodes, about, before: []) }
  var stage = begun(note: None, crew, memo, show, start, jobs, work, seen: see).stage
  var said: List<ReadLine> = []
  var numbers: Map<Text, Int> = [:]
  var last = 0
  var chosen: Option<ReadLine> = None
  crew.listen(terminal)
  while true {
    var now = readings(stage)
    for line in now {
      if line.can is Nothing or numbers[line.key] is Some(_) { continue }
      last += 1
      numbers[line.key] = last
    }
    const known = numbers
    const all = now.map(fn(line) {
      const words = with_marks(line.words)
      if known[line.key] is Some(number) { line.copy(words: "[{number}] {words}") } else { line.copy(words) }
    })
    for line in said {
      if not all.any(fn(other) { other.key == line.key }) {
        terminal.print("Gone: {line.words}")
        numbers = numbers.remove(line.key)
      }
    }
    var before: Map<Text, Text> = [:]
    for line in said { before[line.key] = line.words }
    for line in all {
      if before[line.key] != Some(line.words) { terminal.print(line.words) }
    }
    said = all
    var asked: Option<Action> = None
    while true {
      asked = if crew.next() { crew.asked() } else { None }
      if asked is None or is_wanted(crew, running: stage.running) { break }
    }
    if asked is Some(_) {
      stage = go(stage, asked)
      continue
    }
    const typed = crew.line(terminal) else break
    const line = chosen
    chosen = None
    if line is Some(there) {
      const is_here = said.any(fn(other) { other.key == there.key })
      if not is_here {
        terminal.print("That is gone.")
        continue
      }
      match there.can {
        Types => {
          stage = finished(stage: letters(stage, place: there.place, text: typed, go), place: there.place, go)
          const enter = match box_at(nodes: stage.seen, place: there.place) {
            Some(found) => found.enter
            None => None
          }
          stage = go(stage, asked: enter)
        }
        Slides(least, most, change) => {
          const value = scan_decimal(typed)
          if value is Some(far) and far >= least and far <= most { stage = go(stage, asked: Some(change(far))) } else { terminal.print("That is not a number from {least} to {most}.") }
        }
        Chooses(options, change) => {
          if options.contains(typed) { stage = go(stage, asked: Some(change(typed))) } else { terminal.print("That is not one of them.") }
        }
        Dates(change) => {
          if scan_date(typed) is Some(day) { stage = go(stage, asked: Some(change(day))) } else { terminal.print("That is not a day such as 2026-12-26.") }
        }
        Hands(given) => {
          if file_bytes(typed) is Some(bytes) { stage = go(stage, asked: Some(given([Given(name: file_name(typed), kind: file_kind(typed), bytes)]))) } else { terminal.print("This file could not be read.") }
        }
        Drops(drop) => {
          const lands = stage.seen.any(fn(node) { if node.what is ALanding(label) { label == typed } else { false } })
          stage = go(stage, asked: Some(drop(Drop(across: 0, down: 0, speed_across: 0, speed_down: 0, onto: if lands { Some(typed) } else { None }))))
        }
        _ => {}
      }
      continue
    }
    if typed == "" {
      said = []
      continue
    }
    const wanted = scan_int(typed)
    const found = said.filter(fn(line) { wanted is Some(_) and known[line.key] == wanted }).first()
    if found is Some(there) {
      if there.can is Presses(press) { stage = go(stage, asked: Some(press)) } else {
        chosen = found
        terminal.print(asks(there))
      }
    } else { terminal.print("Type one of the numbers, or nothing to read everything again.") }
  }
}

fn keep_shown<S, J>(screen: Screen, stage: Standing<S, J>, theme: Theme) {
  screen_shows(screen, lines: shown_lines(stage))
  screen_keeps(screen, nodes: typed_in(nodes: stage.nodes, typing: stage.typing), notice: stage.notice else "", theme)
}

fn shown_lines<S, J>(stage: Standing<S, J>) -> List<Text> {
  const lines = lines_of(nodes: stage.seen, typing: stage.typing)
  const words = stage.notice else return lines
  var all = [words]
  for line in lines { all = all.add(line) }
  all
}

fn nodes_of(shows: View, kept: Map<Text, Memory>, memo: Memo, changed: List<Text>) -> List<Node> {
  memo.start(changed)
  shows.nodes(Place(path: "", kept, memo: Some(memo)))
}

fn box_at(nodes: List<Node>, place: Text) -> Option<Slot> {
  boxes(nodes, wanted: fn(at, label) { at == place }).first()
}

fn letters<S, J>(stage: Standing<S, J>, place: Text, text: Text, go: fn(stage: Standing<S, J>, asked: Option<Action>) -> Standing<S, J>) -> Standing<S, J> {
  const box = box_at(nodes: stage.seen, place)
  const before = stage.typing[place] else Typing(own: "", given: "", told: None, changed: false)
  const change = match box {
    Some(there) => there.change
    None => None
  }
  const asked = match change {
    Some(change_to) => Some(change_to(text))
    None => None
  }
  const told = if asked is Some(_) { Some(text) } else { before.told }
  var typing = stage.typing
  typing[place] = Typing(own: text, given: before.given, told, changed: true)
  go(stage: stage.copy(typing), asked)
}

fn finished<S, J>(stage: Standing<S, J>, place: Text, go: fn(stage: Standing<S, J>, asked: Option<Action>) -> Standing<S, J>) -> Standing<S, J> {
  const before = stage.typing[place] else return stage
  if not before.changed { return stage }
  const done = match box_at(nodes: stage.seen, place) {
    Some(there) => there.done
    None => None
  }
  const asked = match done {
    Some(tell) => Some(tell(before.own))
    None => None
  }
  var typing = stage.typing
  const told = if asked is Some(_) { Some(before.own) } else { before.told }
  typing[place] = before.copy(told, changed: false)
  if asked is Some(_) { go(stage: stage.copy(typing), asked) } else { stage.copy(typing) }
}

fn stepped<S, J, E, F>(stage: Standing<S, J>, asked: Option<Action>, seen: fn(List<Node>) -> List<Node>, memo: Memo, show: fn(S) -> View, act: fn(now: S, what: Action) -> S fails E, save: fn(S) fails F, jobs: fn(S) -> List<J>, record: Option<fn(Did)>) -> Standing<S, J> {
  const first = asked else return stage.copy(notice: None)
  const after = attempted(what: Showing, do: fn() {
    var now = stage.now
    var kept = memories(nodes: stage.nodes, before: [:])
    var changed: List<Text> = []
    var done: List<Did> = []
    var ran = false
    var next = Some(first)
    while next is Some(what) {
      next = None
      if record is Some(_) { done = done.add(did(what)) }
      match action_place(what) {
        None => {
          now = try act(now, what)
          ran = true
        }
        Some(place) => {
          if keeper_at(nodes: stage.nodes, place) is Some(act_there) {
            const acted = act_there(what)
            kept[place] = acted.memory
            changed = changed.add(place)
            next = acted.then
          }
        }
      }
    }
    const nodes = nodes_of(shows: show(now), kept, memo, changed)
    const all = seen(nodes)
    shortcuts_differ(all)
    one_is_chosen(all)
    const typing = typed_anew(nodes: all, typing: stage.typing)
    const wanted = jobs(now)
    if ran { try save(now) }
    if record is Some(note) {
      for one in done { note(one) }
    }
    Standing(now, nodes, seen: all, typing, notice: None, wanted, running: stage.running)
  })
  if after is Some(all) { return all }
  memo.forget()
  stage.copy(notice: attempt_words())
}

fn did(what: Action) -> Did {
  const written = try_json(action_words(what))
  if written is Fields(fields) {
    for name, values in fields {
      const place = action_place(what) else ""
      return Did(name: action_name(what), values: without_place(values, place), place)
    }
  }
  Did(name: action_name(what), values: Fields([:]), place: "")
}
fn without_place(values: Json, place: Text) -> Json {
  if place == "" { return values }
  if values is Fields(fields) { return Fields(fields.remove("place")) }
  values
}
fn try_json(text: Text) -> Json {
  match Json.read(text) {
    all => all
    BadJson => Null
  }
}
fn action_words(what: Action) -> Text native "action_words"
fn action_name(what: Action) -> Text native "action_name"

recursive fn everything(nodes: List<Node>, before: List<Node>) -> List<Node> ends "At what holds nothing." {
  var all = before
  for node in nodes {
    if not (node.what is Keeper) { all = all.add(node) }
    all = everything(nodes: node.inside, before: all)
  }
  all
}

fn shortcuts_differ(nodes: List<Node>) {
  var seen: Map<Set<Key>, Text> = [:]
  for node in nodes {
    if node.what is AShortcut(label, keys) {
      const all = Set(keys)
      if seen[all] is Some(other) { bug "the shortcuts {other} and {label} have the same keys" }
      seen[all] = label
    }
  }
}

fn typed_anew(nodes: List<Node>, typing: Map<Text, Typing>) -> Map<Text, Typing> {
  var all: Map<Text, Typing> = [:]
  for node in nodes {
    if node.what is AField(text) {
      const before = typing[node.place] else Typing(own: text, given: text, told: None, changed: false)
      const takes = text != before.given and before.told != Some(text)
      all[node.place] = if takes { Typing(own: text, given: text, told: None, changed: false) } else { before.copy(given: text) }
    }
  }
  all
}

recursive fn memories(nodes: List<Node>, before: Map<Text, Memory>) -> Map<Text, Memory> ends "At what holds nothing." {
  var all = before
  for node in nodes {
    if node.what is Keeper(memory) { all[node.place] = memory }
    all = memories(nodes: node.inside, before: all)
  }
  all
}

recursive fn keeper_at(nodes: List<Node>, place: Text) -> Option<fn(Action) -> Acted> ends "At what holds nothing." {
  for node in nodes {
    if node.what is Keeper(act) and node.place == place { return Some(act) }
    const found = keeper_at(nodes: node.inside, place)
    if found is Some(_) { return found }
  }
  None
}

type Bars = Without | Above | Below
type Phrase = Plain(words: Text) | Styled(words: Text, look: Int) | Link(words: Text)
type Mark =
  Box(left: Decimal, top: Decimal, wide: Decimal, tall: Decimal)
  | Oval(left: Decimal, top: Decimal, wide: Decimal, tall: Decimal)
  | Line(from: Point, end: Point)
  | Path(from: Point, legs: List<Leg>, closed: Bool)
  | Letters(words: Text, place: Point, anchor: Align)
  | Image(from: Source, left: Decimal, top: Decimal, wide: Decimal, tall: Decimal)
  | Painted(look: List<Trait>, shapes: List<Mark>)
  | Part(label: Text, shapes: List<Mark>)
  | Spot(label: Text, shapes: List<Mark>)
type Sketch =
  Room(across: Bool, gap: Measure, align: Align, wrap: Bool)
  | Words(words: Text, tone: Tone)
  | Prose(parts: List<Phrase>)
  | Readout(label: Text, words: Text)
  | Button(label: Text, tone: Tone, copies: Option<Text>)
  | Picker(label: Text, tone: Tone)
  | Shortcut(label: Text, keys: List<Key>)
  | Toggle(label: Text, on: Bool)
  | Field(label: Text, text: Text, lines: Int, offers: List<Text>, enters: Bool, kind: Kind)
  | Page(title: Text, back: Bool, address: Option<Text>)
  | Tile(label: Text, selected: Option<Bool>)
  | Slider(label: Text, value: Decimal, least: Decimal, most: Decimal)
  | Tabs(tabs: List<Flap>)
  | Choice(label: Text, options: List<Text>, chosen: Text)
  | DayField(label: Text, day: Text)
  | Picture(label: Text, from: Source)
  | Grid(columns: List<Columns>, gap: Measure, align: Align)
  | Stack(align: Align)
  | Scroll(along: Along, label: Option<Text>)
  | Sheet(title: Text, close: Bool)
  | Menu(label: Text, list: Int)
  | Popup(side: Side, align: Align)
  | Feed(label: Text)
  | Progress(label: Text, part: Option<Decimal>)
  | Hint(words: Text)
  | Drawing(label: Text, shapes: List<Mark>, framed: Bool)
  | Drag(label: Text, along: Along)
  | Landing(label: Text, takes: Bool)
  | Video(label: Text, from: Source, playing: Bool, at: Duration, volume: Decimal, captions: Option<Captions>, controls: Controls)
  | Sound(from: Source, playing: Bool, volume: Decimal, again: Bool, tells: Bool)
  | Frame(label: Text, file: Int, devices: List<Text>, hears: List<Text>)
type Order =
  Start(theme: Theme)
  | Look(number: Int, traits: List<Trait>)
  | Add(element: Int, look: Int, shows: Sketch)
  | Change(element: Int, look: Int, shows: Sketch)
  | Holds(element: Int, inputs: List<Holding>)
  | Misfit(element: Int, why: Text)
  | Move(inside: Int, order: List<Int>)
  | Gone(element: Int)
  | Went(element: Int, across: Int, down: Int)
  | Say(words: Option<Text>)
  | Count(count: Int)
type Report =
  Hello(address: Text)
  | Pressed(element: Int, part: Option<Text>)
  | Changed(element: Int, text: Text)
  | Done(element: Int, text: Text)
  | Entered(element: Int)
  | Slid(element: Int, value: Decimal)
  | Chose(element: Int, value: Text)
  | Back(element: Int)
  | Space(element: Int, room: Size)
  | Dropped(element: Int, across: Decimal, down: Decimal, speed_across: Decimal, speed_down: Decimal, onto: Option<Text>)
  | Ticked(element: Int, tick: Tick)
  | Heard(element: Int, event: Played)
  | Handed(element: Int, files: List<Given>)
  | Called(element: Int, input: Text, value: Text)
  | Opened(address: Text)
  | Aside(spots: List<Scrolled>)
type Scrolled {
  element: Int
  across: Int
  down: Int
}
type Told {
  count: Int
  what: Report
}
type Put {
  look: Int
  shows: Sketch
}
type Drawn {
  draw: fn(Size) -> List<Shape>
  room: Size
  shapes: List<Shape>
}
type Board {
  last: Int
  numbers: Map<Text, Int>
  shown: Map<Int, Put>
  orders: Map<Int, List<Int>>
  looks: Map<List<Trait>, Int>
  given: Map<Int, List<Holding>>
  said: Option<Text>
  new: List<Order>
}
fn blank_board(theme: Theme) -> Board {
  Board(last: 0, numbers: [:], shown: [:], orders: [:], looks: [:], given: [:], said: None, new: [Start(theme)])
}

fn is_mock(screen: Screen) -> Bool native "screen_mocked"
fn open_page(crew: Crew, name: Text, net: Option<Network>) native "open_layer"
fn send_page(crew: Crew, words: Text) native "send_layer"
fn has_page(crew: Crew) -> Bool native "has_layer"
fn Crew.report() -> Option<Text> native "crew_report"
fn same_drawing(one: fn(Size) -> List<Shape>, other: fn(Size) -> List<Shape>) -> Bool native "same_function"

fn run_page<S, J: Equal, E, F>(name: Text, net: Option<Network>, about: Around, crew: Crew, show: fn(S) -> View, start: S, act: fn(now: S, what: Action) -> S fails E, save: fn(S) fails F, jobs: fn(S) -> List<J>, work: fn(job: J, tell: fn(Action)) -> Action, opened: Option<fn(Text) -> Action>, record: Option<fn(Did)>) {
  open_page(crew, name, net)
  const plain = in_rows()
  const own: Bars = if has_bar() { Below } else if has_controls() { Above } else { Without }
  const memo = new_memo()
  const left = take_note()
  const note = if left is Some(words) { note_in(words) } else { None }
  const start_from = begun(note, crew, memo, show, start, jobs, work, seen: fn(nodes) { everything(nodes, before: []) })
  var stage = start_from.stage
  var spots = start_from.spots
  var board = blank_board(about.theme)
  var rooms: Map<Text, Size> = [:]
  var drawn: Map<Text, Drawn> = [:]
  while crew.next() {
    var asked = crew.asked()
    var count = 0
    var place = ""
    var letters_now: Option<Text> = None
    var is_done = false
    var refused: Option<Text> = None
    if asked is Some(_) {
      if not is_wanted(crew, running: stage.running) { continue }
    } else {
      const words = crew.report() else continue
      const told = heard(words) else continue
      count = told.count
      const reporter = number_of(told.what)
      if reporter > 0 {
        place = place_of(board, number: reporter)
        if place == "" {
          send_page(crew, words: Json.write([Count(count)]))
          continue
        }
      }
      const spots = match drawn[place] {
        Some(there) => there.shapes
        None => []
      }
      match told.what {
        Hello(address) => {
          board = blank_board(about.theme)
          rooms = [:]
          drawn = [:]
          if address != "" and opened is Some(lead) { asked = Some(lead(address)) }
        }
        Opened(address) => {
          if opened is Some(lead) { asked = Some(lead(address)) }
        }
        Aside(spots: scrolled) => {
          var all: Map<Text, Stood> = [:]
          for spot in scrolled { all[place_of(board, number: spot.element)] = Stood(across: spot.across, down: spot.down) }
          put_note(words: if has_secret(nodes: stage.seen) { "" } else { noted(stage, spots: all) })
          continue
        }
        Space(room) => { rooms[place] = room }
        Changed(text) => { letters_now = Some(text) }
        Done(text) => {
          const there = at_place(nodes: stage.seen, place)
          if there is Some(node) and node.what is ADayField(change, day) {
            if text == day_words(day) { continue }
            if scan_date(text) is Some(given) { asked = Some(change(given)) } else { refused = Some("\"{text}\" is not a day such as 2026-12-26.") }
          } else {
            letters_now = Some(text)
            is_done = true
          }
        }
        Called(element, input, value) => {
          const there = at_place(nodes: stage.seen, place) else continue
          if there.what is AFrame(inputs) {
            match hearing(inputs, input, value) {
              Fits(does) => { asked = Some(does) }
              Misfits(why) => { board.new = board.new.add(Misfit(element, why)) }
            }
          }
        }
        _ => {
          const there = at_place(nodes: stage.seen, place)
          const node = if there is Some(_) { there } else { at_place(nodes: everything(nodes: board_nodes(nodes: stage.nodes, plain, own), before: []), place) }
          asked = asked_by(node, what: told.what, spots)
          if told.what is Entered and there is Some(field) and field.what is ADayField { refused = stage.notice }
        }
      }
    }
    const before = stage
    const what = asked
    const rooms_now = rooms
    const drawn_now = drawn
    const go = fn(stage: Standing<S, J>, asked: Option<Action>) {
      const after = stepped(stage, asked, seen: fn(nodes) {
        const all = everything(nodes, before: [])
        if drawings(nodes: all, rooms: rooms_now, before: drawn_now).count < 0 { [] } else { all }
      }, memo, show, act, save, jobs, record)
      after.copy(running: kept_up(crew, before: after.running, wanted: after.wanted, work))
    }
    if letters_now is Some(text) {
      if is_done { stage = finished(stage: typed_now(stage, place, text), place, go) } else { stage = letters(stage, place, text, go) }
    } else if what is Some(_) {
      stage = go(stage, asked: what)
    } else { stage = stage.copy(notice: refused) }
    if not has_page(crew) { continue }
    const now_seen = stage.seen
    const shapes = attempted(what: Showing, do: fn() { drawings(nodes: now_seen, rooms: rooms_now, before: drawn_now) })
    if shapes is Some(made) { drawn = made } else { stage = before.copy(notice: attempt_words(), running: stage.running) }
    board = painted(board, nodes: board_nodes(nodes: stage.nodes, plain, own), drawn, notice: stage.notice)
    var orders = board.new
    for place, spot in spots {
      if board.numbers[place] is Some(element) { orders = orders.add(Went(element, across: spot.across, down: spot.down)) }
    }
    spots = [:]
    if count > 0 { orders = orders.add(Count(count)) }
    if not orders.is_empty() { send_page(crew, words: Json.write(orders)) }
    board.new = []
  }
}

fn heard(words: Text) -> Option<Told> {
  const told: Told = match Json.read(words) {
    all => all
    BadJson => return None
  }
  Some(told)
}
fn number_of(what: Report) -> Int {
  match what {
    Hello | Opened | Aside => 0
    Pressed(element) => element
    Changed(element) => element
    Done(element) => element
    Entered(element) => element
    Slid(element) => element
    Chose(element) => element
    Back(element) => element
    Space(element) => element
    Dropped(element) => element
    Ticked(element) => element
    Heard(element) => element
    Handed(element) => element
    Called(element) => element
  }
}
fn place_of(board: Board, number: Int) -> Text {
  for place, known in board.numbers {
    if known == number { return place }
  }
  ""
}
fn at_place(nodes: List<Node>, place: Text) -> Option<Node> { nodes.filter(fn(node) { node.place == place }).first() }
fn typed_now<S, J>(stage: Standing<S, J>, place: Text, text: Text) -> Standing<S, J> {
  const before = stage.typing[place] else return stage
  var typing = stage.typing
  typing[place] = before.copy(own: text, changed: true)
  stage.copy(typing)
}

fn has_secret(nodes: List<Node>) -> Bool {
  nodes.any(fn(node) { if node.what is AField(kind) { kind == Secret } else { false } })
}

fn board_nodes(nodes: List<Node>, plain: Bool, own: Bars) -> List<Node> { if plain { in_plain(nodes) } else if own == Without { nodes } else { with_bars(nodes, own) } }
recursive fn with_bars(nodes: List<Node>, own: Bars) -> List<Node> ends "At what holds nothing." {
  nodes.map(fn(node) {
    const inside = with_bars(nodes: node.inside, own)
    if node.what is ATabs {
      const bar = Node(place: "{node.place}/tabs", what: node.what, look: if own == Below { [Pinned(side: Bottom)] } else { [] }, inside: [])
      node.copy(what: Room(across: false, gap: Medium, align: Start, wrap: false), inside: if own == Below { inside.add(bar) } else { [bar].joined(other: inside) })
    } else { node.copy(inside) }
  })
}
recursive fn in_plain(nodes: List<Node>) -> List<Node> ends "At what holds nothing." {
  nodes.map(fn(node) {
    const inside = in_plain(nodes: node.inside)
    const place = node.place
    match node.what {
      ATabs(tabs) => {
        var row: List<Node> = []
        for at, tab in tabs {
          const one = tab_of(tab)
          const tone: Tone = if one.selected { Strong } else { Plain }
          row = row.add(Node(place: "{place}/tab {at}", what: AButton(label: one.label, press: tab_press(tab), tone, copies: None), look: [], inside: []))
        }
        const bar = Node(place: "{place}/tabs", what: Room(across: true, gap: Small, align: Start, wrap: true), look: [], inside: row)
        var all = [bar]
        for one in inside { all = all.add(one) }
        node.copy(what: Room(across: false, gap: Medium, align: Start, wrap: false), inside: all)
      }
      AChoice(label, options, chosen, change) => {
        var list: List<Node> = []
        for at, option in options { list = list.add(Node(place: "{place}/option {at}", what: AButton(label: option, press: change(option), tone: Plain, copies: None), look: [], inside: [])) }
        node.copy(what: AMenu(label: said(label, value: chosen), list: []), inside: list)
      }
      ADayField(label, day) => node.copy(what: AField(label, text: day_words(day), lines: 1, offers: [], change: None, done: None, enter: None, kind: Plain))
      _ => node.copy(inside)
    }
  })
}
fn asked_by(node: Option<Node>, what: Report, spots: List<Shape>) -> Option<Action> {
  const there = node else return None
  match what {
    Pressed(part) => match there.what {
      AButton(press) => Some(press)
      AToggle(press) => Some(press)
      ATile(press) => Some(press)
      AShortcut(press) => Some(press)
      ATabs(tabs) => tab_at(tabs, part: part else "")
      AProse(parts) => link_at(parts, part: part else "")
      ADrawing => spot_at(shapes: spots, label: part else "")
      _ => None
    }
    Entered => match there.what {
      AField(enter) => enter
      _ => None
    }
    Slid(value) => match there.what {
      ASlider(least, most, change) => if value < least or value > most { None } else { Some(change(value)) }
      _ => None
    }
    Chose(value) => match there.what {
      AChoice(options, change) => if options.contains(value) { Some(change(value)) } else { None }
      ADayField(change) => match scan_date(value) {
        Some(day) => Some(change(day))
        None => None
      }
      _ => None
    }
    Back => match there.what {
      APage(back) => back
      ASheet(close) => close
      APopup(close) => Some(close)
      _ => None
    }
    Dropped(across, down, speed_across, speed_down, onto) => match there.what {
      ADrag(drop) => Some(drop(Drop(across, down, speed_across, speed_down, onto)))
      _ => None
    }
    Ticked(tick) => match there.what {
      ADrawing(frame: Some(give)) => Some(give(tick))
      _ => None
    }
    Heard(event) => match there.what {
      AVideo(tell) => Some(tell(event))
      ASound(tell: Some(tell)) => Some(tell(event))
      _ => None
    }
    Handed(files) => match there.what {
      ALanding(given: Some(hand)) => Some(hand(files))
      APicker(given: hand) => Some(hand(files))
      _ => None
    }
    _ => None
  }
}
fn link_at(parts: List<Wording>, part: Text) -> Option<Action> {
  for at, one in parts {
    if "{at}" == part {
      if one is Link(press) { return Some(press) }
    }
  }
  None
}
fn spot_at(shapes: List<Shape>, label: Text) -> Option<Action> {
  for node in named(shapes, place: "", before: []) {
    if node.what is AShape(label: own, press) and own == label { return press }
  }
  None
}

fn drawings(nodes: List<Node>, rooms: Map<Text, Size>, before: Map<Text, Drawn>) -> Map<Text, Drawn> {
  var all: Map<Text, Drawn> = [:]
  for node in nodes {
    if node.what is ADrawing(label, draw) {
      const room = rooms[node.place] else continue
      if before[node.place] is Some(old) {
        if old.room == room and same_drawing(one: old.draw, other: draw) {
          all[node.place] = old
          continue
        }
      }
      const shapes = draw(room)
      if parts(shapes, of: label, place: node.place, before: []).count < 0 { continue }
      all[node.place] = Drawn(draw, room, shapes)
    }
  }
  all
}

fn painted(board: Board, nodes: List<Node>, drawn: Map<Text, Drawn>, notice: Option<Text>) -> Board {
  const all = everything(nodes, before: [])
  var last = board.last
  var numbers: Map<Text, Int> = [:]
  var fresh: Set<Int> = Set([])
  for node in all {
    const known = board.numbers[node.place]
    if known is None {
      last += 1
      fresh = fresh.add(last)
    }
    numbers[node.place] = known else last
  }
  var new = board.new
  var shown = board.shown
  var orders = board.orders
  var given = board.given
  for place, number in board.numbers {
    if numbers[place] is None {
      new = new.add(Gone(number))
      shown = shown.remove(number)
      orders = orders.remove(number)
      given = given.remove(number)
    }
  }
  var looks = board.looks
  for node in all {
    for look in looks_of(node) {
      if not look.is_empty() and looks[look] is None {
        const number = looks.count + 1
        looks[look] = number
        new = new.add(Look(number, traits: look))
      }
    }
    const number = numbers[node.place] else 0
    const put = Put(look: looks[node.look] else 0, shows: sketch(node, drawn, looks))
    if shown[number] != Some(put) {
      new = new.add(if fresh.contains(number) { Add(element: number, look: put.look, shows: put.shows) } else { Change(element: number, look: put.look, shows: put.shows) })
      shown[number] = put
    }
    if node.what is AFrame(inputs) {
      const known = given[number] else []
      const holdings = holdings_in(inputs)
      const changed = holdings.filter(fn(holding) { not known.contains(holding) })
      if not changed.is_empty() {
        new = new.add(Holds(element: number, inputs: changed))
        given[number] = holdings
      }
    }
  }
  const front = numbered(nodes, numbers)
  if (orders[0] else []) != front {
    new = new.add(Move(inside: 0, order: front))
    orders[0] = front
  }
  for node in all {
    const number = numbers[node.place] else 0
    const order = numbered(nodes: node.inside, numbers)
    if (orders[number] else []) != order {
      new = new.add(Move(inside: number, order))
      orders[number] = order
    }
  }
  if board.said != notice { new = new.add(Say(notice)) }
  Board(last, numbers, shown, orders, looks, given, said: notice, new)
}
recursive fn typed_in(nodes: List<Node>, typing: Map<Text, Typing>) -> List<Node> ends "At what holds nothing." {
  nodes.map(fn(node) {
    const inside = typed_in(nodes: node.inside, typing)
    if node.what is AField(label, lines, offers, change, done, enter, kind) {
      if typing[node.place] is Some(typed) { return node.copy(what: AField(label, text: typed.own, lines, offers, change, done, enter, kind)) }
    }
    node.copy(inside)
  })
}
fn drawn_spaces(orders: Text, columns: Int, rows: Int) -> List<Text> native "drawn_spaces"
fn drawn_rows(orders: Text, columns: Int, rows: Int) -> List<Text> native "drawn_rows"
fn drawn_as(nodes: List<Node>, notice: Option<Text>, theme: Theme, columns: Int, rows: Int) -> List<Text> {
  const plain = in_plain(nodes)
  const first = painted(board: blank_board(theme), nodes: plain, drawn: [:], notice)
  var rooms: Map<Text, Size> = [:]
  for line in drawn_spaces(orders: Json.write(first.new), columns, rows) {
    const told = heard(line) else continue
    if told.what is Space(element, room) { rooms[place_of(board: first, number: element)] = room }
  }
  const drawn = drawings(nodes: everything(nodes, before: []), rooms, before: [:])
  drawn_rows(orders: Json.write(painted(board: blank_board(theme), nodes: plain, drawn, notice).new), columns, rows)
}
fn holdings_in(inputs: List<Input>) -> List<Holding> {
  var all: List<Holding> = []
  for input in inputs {
    if input is Holds(holding) { all = all.add(holding) }
  }
  all
}
fn heard_in(inputs: List<Input>) -> List<Text> {
  var all: List<Text> = []
  for input in inputs {
    if input is Hears(name) { all = all.add(name) }
  }
  all
}
fn numbered(nodes: List<Node>, numbers: Map<Text, Int>) -> List<Int> {
  if nodes.is_empty() { return [] }
  flat(nodes, before: []).map(fn(node) { numbers[node.place] else 0 })
}
fn looks_of(node: Node) -> List<List<Trait>> {
  var all = [node.look]
  if node.what is AMenu(list) { all = all.add(list) }
  if node.what is AProse(parts) {
    for part in parts {
      if part is Styled(look) { all = all.add(look) }
    }
  }
  all
}

fn sketch(node: Node, drawn: Map<Text, Drawn>, looks: Map<List<Trait>, Int>) -> Sketch {
  match node.what {
    Keeper => Words(words: "", tone: Plain)
    Room(across, gap, align, wrap) => Room(across, gap, align, wrap)
    AWords(words, tone) => Words(words, tone)
    AProse(parts) => Prose(parts.map(fn(part) {
      match part {
        Plain(words) => Plain(words)
        Styled(words, look) => Styled(words, look: looks[look] else 0)
        Link(words) => Link(words)
      }
    }))
    AReadout(label, words) => Readout(label, words)
    AButton(label, tone, copies) => Button(label, tone, copies)
    APicker(label, tone) => Picker(label, tone)
    AShortcut(label, keys) => Shortcut(label, keys)
    AToggle(label, on) => Toggle(label, on)
    AField(label, text, lines, offers, enter, kind) => Field(label, text, lines, offers, enters: enter is Some, kind)
    ATabs(tabs) => Tabs(tabs.map(tab_of))
    AChoice(label, options, chosen) => Choice(label, options, chosen)
    ADayField(label, day) => DayField(label, day: day_words(day))
    APage(title, back, address) => Page(title, back: back is Some(_), address)
    ATile(label, selected) => Tile(label, selected)
    ASlider(label, value, least, most) => Slider(label, value, least, most)
    APicture(label, from) => Picture(label, from)
    AGrid(columns, gap, align) => Grid(columns, gap, align)
    AStack(align) => Stack(align)
    AScroll(along, label) => Scroll(along, label)
    ASheet(title, close) => Sheet(title, close: close is Some(_))
    AMenu(label, list) => Menu(label, list: looks[list] else 0)
    APopup(side, align) => Popup(side, align)
    AFeed(label) => Feed(label)
    AProgress(label, part) => Progress(label, part)
    AHint(words) => Hint(words)
    ADrawing(label, frame) => {
      const shapes = match drawn[node.place] {
        Some(there) => marks(there.shapes)
        None => []
      }
      Drawing(label, shapes, framed: frame is Some(_))
    }
    AShape(label) => Words(words: label, tone: Plain)
    ADrag(label, along) => Drag(label, along)
    ALanding(label, given) => Landing(label, takes: given is Some(_))
    AVideo(label, from, playing, at, volume, captions, controls) => Video(label, from, playing, at, volume, captions, controls)
    ASound(from, playing, volume, again, tell) => Sound(from, playing, volume, again, tells: tell is Some(_))
    AFrame(label, file, devices, inputs) => Frame(label, file, devices, hears: heard_in(inputs))
  }
}
recursive fn marks(shapes: List<Shape>) -> List<Mark> ends "At a shape with none inside." {
  var all: List<Mark> = []
  for shape in shapes {
    const mark: Mark = match shape {
      Box(left, top, wide, tall) => Box(left, top, wide, tall)
      Oval(left, top, wide, tall) => Oval(left, top, wide, tall)
      Line(from, end) => Line(from, end)
      Path(from, legs, closed) => Path(from, legs, closed)
      Letters(words, place, anchor) => Letters(words, place, anchor)
      Image(from, left, top, wide, tall) => Image(from, left, top, wide, tall)
      Painted(look, shapes) => Painted(look, shapes: marks(shapes))
      Part(label, shapes) => Part(label, shapes: marks(shapes))
      Spot(label, shapes) => Spot(label, shapes: marks(shapes))
    }
    all = all.add(mark)
  }
  all
}
