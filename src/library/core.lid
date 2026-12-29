goal Lidra "What every program can use without importing it."

module Lidra for Lidra

export type Option<T> = None | Some(value: T)
export type List<T> native
export type Map<K: Equal, V> native
export type Set<T: Equal> native
export type Bytes native
export type Terminal native
export type Files native
export type Reader native
export type Writer native
export type Editor native
export type ByteOrder = Big | Little
export type Lines native
export type Settings native
export type System = Linux | Mac | Windows | Web
export type Typed native
export type About {
  size: Int
  changed: Time
  is_folder: Bool
}
export type Random native
export type Dice { seed: Int }
export type Roll {
  number: Int
  dice: Dice
}
export type Programs native
export type Ran {
  code: Int
  printed: Text
  complained: Text
}
export type Running native
export type Network native
export type Request {
  address: Text
  method: Text
  headers: Map<Text, Text>
  body: Bytes
}
export type Answer {
  status: Int
  headers: Map<Text, Text>
  body: Bytes
}
export type Reach = ThisMachine | Everyone
export type Connection native
export type Messages native
type Held native
type CHeld native
type CCall native
type CShut<T> native
export type Any { it: Held }
type FarFault {
  name: Text
  code: Text
  said: Text
  trace: Text
  about: Text
  kinds: Text
}
type FarTried {
  answer: Text
  fault: FarFault
}
type Mocked {
  answers: Map<Text, Text>
  never_answers: List<Text>
  by: fn(Request) -> Answer
  services: List<Service>
}
type Service {
  name: Text
  at: Text
  answer: fn(Request) -> Answer
  trouble: Locked<Trouble>
  names: List<Text>
  does: List<fn(List<Text>) -> Text>
}
export type Recording { it: Service }
type Recorded {
  name: Text
  recorded: Date
  asked: List<Exchange>
}
type Exchange {
  method: Text
  path: Text
  headers: Map<Text, Text>
  body: Option<Text>
  body_bytes: Option<Bytes>
  status: Int
  gave: Map<Text, Text>
  answer: Option<Text>
  answer_bytes: Option<Bytes>
}
type MockOf<S: Data> {
  kept: Locked<S>
  service: Service
}
export type Trouble = Fine | Slow(by: Duration) | Broken | Down | Silent | AnswerLost
export type Printed native
export type Clock native
export type Queue<T: Data> native
export type Locked<T: Data> native
type Joint {
  turn: Int
  before: Int
  after: Int
}
export type Pool<T> {
  count: Int
  items: List<Option<T>>
  links: List<Joint>
  first: Int
  last: Int
  free: Int
}
export type Ref<T> {
  place: Int
  turn: Int
}
export type Rank<T> { order: fn(items: List<T>, stable: Bool) -> List<Int> }
export type Duration: Decimal "A length of time, in seconds, so that a number of minutes is never taken for one."
export type Time: Decimal "One moment, the same for everybody, in seconds since 1970 began in UTC."
export type Date {
  year: Int
  month: Int
  day: Int
  rule NoSuchDate "There is no such day on the calendar." {
    year >= 1 and year <= 9999 and month >= 1 and month <= 12 and day >= 1 and day <= days_in(year, month)
  }
}
export type TimeOfDay {
  hour: Int
  minute: Int
  second: Decimal
  rule NoSuchTime "No clock shows that time." {
    hour >= 0 and hour <= 23 and minute >= 0 and minute <= 59 and second >= 0 and second < 60
  }
}
export type LocalTime {
  date: Date
  time: TimeOfDay
}
export type Zone native
export type ZonedTime {
  time: Time
  zone: Zone
}
export type Period {
  years: Int
  months: Int
  days: Int
}
export type DateRange {
  start: Date
  finish: Date
}
export type YearMonth {
  year: Int
  month: Int
  rule NoSuchMonth "A month is from 1 to 12, in a year from 1 to 9999." { year >= 1 and year <= 9999 and month >= 1 and month <= 12 }
}
export type MonthDay {
  month: Int
  day: Int
  rule NoSuchDay "No year has that day." { month >= 1 and month <= 12 and day >= 1 and day <= days_in(year: 2000, month: month) }
}
export type YearWeek {
  year: Int
  week: Int
  rule NoSuchWeek "That year has no such week." { year >= 1 and year <= 9999 and week >= 1 and week <= weeks_in(year) }
}
export type CalendarPart = Week | Month | Quarter | Year
export type Weekday = Monday | Tuesday | Wednesday | Thursday | Friday | Saturday | Sunday
export type Json = Null | Flag(on: Bool) | Number(value: Decimal) | Words(text: Text) | Items(items: List<Json>) | Fields(fields: Map<Text, Json>)
export type Names = Exact | Camel | Dashed
export type Entry<K: Equal, V> {
  key: K
  value: V
}
export type Pair<A, B> {
  left: A
  right: B
}

export error DivideByZero "Can't divide by 0."
export error NotANumber(text: Text) "\"{text}\" is not a number."
export error TooBig "That number is too big, or too small, for where it goes."
export error NoSuchItem(at: Int) "There is nothing at position {at}."
export error NotText "These bytes are not text."
export error NotBytes "This text does not stand for bytes."

export error NotADate(text: Text, like: Text) "\"{text}\" is not a date such as {like}."
export error NotATime(text: Text, like: Text) "\"{text}\" is not a time such as {like}."
export error NoSuchZone(name: Text) "There is no time zone called {name}. One is called Europe/Paris."
export error BadJson(at: Text, why: Text) "{at}: {why}"
export error WrongKind(at: Text, why: Text) "{at}: {why}"
export error TooSlow "It took longer than its limit."
export error NoSuchFile(name: Text) "There is no file called {name}."
export error AlreadyThere(name: Text) "There is already a file called {name}."
export error FileError(name: Text, why: Text) "{name} could not be used: {why}."
export error NetworkError(address: Text, status: Option<Int>, why: Text) "{address} could not be used: {why}."
export error ProgramError(name: Text, why: Text) "{name} could not be run: {why}."
export error PythonError(library: Text, name: Text, code: Text, said: Text, trace: Text) "{said}"
export error JavaError(library: Text, name: Text, code: Text, said: Text, trace: Text) "{said}"
export error JSError(library: Text, name: Text, code: Text, said: Text, trace: Text) "{said}"
export error RustError(library: Text, name: Text, code: Text, said: Text, trace: Text) "{said}"
export error GoError(library: Text, name: Text, code: Text, said: Text, trace: Text) "{said}"
export error CError(library: Text, name: Text, code: Text, said: Text, trace: Text) "{said}"

fn read_int(text: Text) -> Int fails NotANumber {
  scan_int(text) else fail NotANumber(text.trimmed())
}
fn read_decimal(text: Text) -> Decimal fails NotANumber {
  scan_decimal(text) else fail NotANumber(text.trimmed())
}
fn scan_int(text: Text) -> Option<Int> native "text_to_int"
fn scan_decimal(text: Text) -> Option<Decimal> native "text_to_decimal"

fn Terminal.print(text: Text) native "terminal_print"
fn Terminal.printed() -> List<Text> native "terminal_printed"
fn Terminal.complain(text: Text) native "terminal_complain"
fn Terminal.complained() -> List<Text> native "terminal_complained"
fn Terminal.ask(text: Text) -> Option<Text> native "terminal_ask"
fn Terminal.lines() -> Typed native "terminal_lines o"
fn next_typed(lines: Typed) -> Option<Text> { typed_next(lines) }
fn typed_next(lines: Typed) -> Option<Text> native "typed_next"
fn mock_terminal(typed: List<Text> = []) -> Terminal native "mock_terminal o"

fn Files.inside(folder: Text) -> Files native "files_inside oo"
fn Files.of_app(name: Text) -> Files native "files_of_app oo"
fn done_with(name: Text, there: Bool) fails NoSuchFile, FileError {
  if file_problem() is Some(why) { fail FileError(name, why) }
  if not there { fail NoSuchFile(name) }
}
fn wrote(name: Text) fails FileError {
  if file_problem() is Some(why) { fail FileError(name, why) }
}
fn Files.read_text(name: Text) -> Text fails NoSuchFile, FileError {
  const found = files_read(self, name)
  try done_with(name, there: found is Some)
  found else ""
}
fn Files.read_bytes(name: Text) -> Bytes fails NoSuchFile, FileError {
  const found = files_bytes(self, name)
  try done_with(name, there: found is Some)
  found else "".bytes
}
fn Files.write_text(name: Text, text: Text) fails FileError {
  files_write(self, name, text)
  try wrote(name)
}
fn Files.write_bytes(name: Text, bytes: Bytes) fails FileError {
  files_write_bytes(self, name, bytes)
  try wrote(name)
}
fn Files.list(folder: Text) -> List<Text> fails NoSuchFile, FileError {
  const found = files_list(self, name: folder)
  try done_with(name: folder, there: found is Some)
  (found else []).sorted()
}
fn Files.about(name: Text) -> About fails NoSuchFile, FileError {
  const found = files_about(self, name)
  try done_with(name, there: found.count > 0)
  About(size: whole(found[0] else 0), changed: Time(found[1] else 0), is_folder: found[2] == Some(1))
}
fn Files.exists(name: Text) -> Bool fails FileError {
  const there = files_exists(self, name)
  try wrote(name)
  there
}
fn Files.make_folder(name: Text) fails FileError {
  files_make_folder(self, name)
  try wrote(name)
}
fn Files.remove(name: Text) fails NoSuchFile, FileError { try done_with(name, there: files_remove(self, name, all: false)) }
fn Files.remove_all(folder: Text) fails NoSuchFile, FileError { try done_with(name: folder, there: files_remove(self, name: folder, all: true)) }
fn Files.copy(from: Text, to: Text) fails NoSuchFile, FileError { try carried(there: files_carry(self, name: from, new_name: to, moves: false), from, to) }
fn Files.move(from: Text, to: Text) fails NoSuchFile, FileError { try carried(there: files_carry(self, name: from, new_name: to, moves: true), from, to) }
fn carried(there: Bool, from: Text, to: Text) fails NoSuchFile, FileError { try done_with(name: if file_problem_there() { to } else { from }, there) }
fn files_carry(self: Files, name: Text, new_name: Text, moves: Bool) -> Bool native "files_carry"
fn file_problem_there() -> Bool native "file_problem_there"
fn files_remove(self: Files, name: Text, all: Bool) -> Bool native "files_remove"
fn files_make_folder(self: Files, name: Text) native "files_make_folder"
fn files_exists(self: Files, name: Text) -> Bool native "files_exists"
fn files_about(self: Files, name: Text) -> List<Decimal> native "files_about"
fn files_list(self: Files, name: Text) -> Option<List<Text>> native "files_list"
fn files_bytes(self: Files, name: Text) -> Option<Bytes> native "files_bytes"
fn files_write_bytes(self: Files, name: Text, bytes: Bytes) native "files_write"
fn Files.open(name: Text) -> Reader fails NoSuchFile, FileError {
  files_open(self, name) else match file_problem() {
    Some(why) => fail FileError(name, why)
    None => fail NoSuchFile(name)
  }
}
fn Files.create(name: Text) -> Writer fails FileError {
  files_create(self, name, adds: false) else fail FileError(name, why: file_problem() else "")
}
fn Files.add_to(name: Text) -> Writer fails FileError {
  files_create(self, name, adds: true) else fail FileError(name, why: file_problem() else "")
}
fn Files.create_new(name: Text) -> Writer fails AlreadyThere, FileError {
  files_create_new(self, name) else match file_problem() {
    Some(why) => fail FileError(name, why)
    None => fail AlreadyThere(name)
  }
}
fn Files.edit(name: Text) -> Editor fails NoSuchFile, FileError {
  files_edit(self, name) else match file_problem() {
    Some(why) => fail FileError(name, why)
    None => fail NoSuchFile(name)
  }
}
fn files_create_new(self: Files, name: Text) -> Option<Writer> native "files_create_new"
fn files_edit(self: Files, name: Text) -> Option<Editor> native "files_edit"
fn files_open(self: Files, name: Text) -> Option<Reader> native "files_open"
fn files_create(self: Files, name: Text, adds: Bool) -> Option<Writer> native "files_create"
fn Reader.lines() -> Lines native "reader_lines o"
fn close_reader(file: Reader) native "close_now"
fn Reader.read(count: Int) -> Bytes fails FileError {
  const found = reader_read(self, count)
  if file_problem() is Some(why) { fail FileError(name: reader_name(self), why) }
  found
}
fn Reader.go_to(place: Int) fails FileError {
  reader_go_to(self, place)
  if file_problem() is Some(why) { fail FileError(name: reader_name(self), why) }
}
fn Reader.place -> Int native "reader_place"
fn Reader.size -> Int native "reader_size"
fn reader_read(self: Reader, count: Int) -> Bytes native "reader_read"
fn reader_go_to(self: Reader, place: Int) native "reader_go_to"
fn reader_name(self: Reader) -> Text native "reader_name"
fn next_lines(lines: Lines) -> Option<Text> fails FileError {
  const line = lines_next(lines)
  if file_problem() is Some(why) { fail FileError(name: lines_name(lines), why) }
  line
}
fn lines_next(lines: Lines) -> Option<Text> native "lines_next"
fn lines_name(lines: Lines) -> Text native "lines_name"
fn Writer.write(text: Text) fails FileError {
  writer_write(self, text)
  if file_problem() is Some(why) { fail FileError(name: writer_name(self), why) }
}
fn Writer.write_bytes(bytes: Bytes) fails FileError {
  writer_write_bytes(self, bytes)
  if file_problem() is Some(why) { fail FileError(name: writer_name(self), why) }
}
fn writer_write_bytes(self: Writer, bytes: Bytes) native "writer_write"
fn Writer.write_line(text: Text) fails FileError { try self.write("{text}\n") }
fn Writer.keep() fails FileError {
  writer_keep(self)
  if file_problem() is Some(why) { fail FileError(name: writer_name(self), why) }
}
fn writer_keep(self: Writer) native "writer_keep"
fn Editor.lines() -> Lines native "editor_lines o"
fn Editor.read(count: Int) -> Bytes fails FileError {
  const found = editor_read(self, count)
  if file_problem() is Some(why) { fail FileError(name: editor_name(self), why) }
  found
}
fn Editor.go_to(place: Int) fails FileError {
  editor_go_to(self, place)
  if file_problem() is Some(why) { fail FileError(name: editor_name(self), why) }
}
fn Editor.place -> Int native "editor_place"
fn Editor.size -> Int native "editor_size"
fn editor_read(self: Editor, count: Int) -> Bytes native "editor_read"
fn editor_go_to(self: Editor, place: Int) native "editor_go_to"
fn editor_name(self: Editor) -> Text native "editor_name"
fn Editor.write(text: Text) fails FileError {
  editor_write(self, text)
  if file_problem() is Some(why) { fail FileError(name: editor_name(self), why) }
}
fn Editor.write_bytes(bytes: Bytes) fails FileError {
  editor_write_bytes(self, bytes)
  if file_problem() is Some(why) { fail FileError(name: editor_name(self), why) }
}
fn Editor.write_line(text: Text) fails FileError { try self.write("{text}\n") }
fn Editor.cut(at: Int) fails FileError {
  editor_cut(self, at)
  if file_problem() is Some(why) { fail FileError(name: editor_name(self), why) }
}
fn Editor.keep() fails FileError {
  editor_keep(self)
  if file_problem() is Some(why) { fail FileError(name: editor_name(self), why) }
}
fn editor_write(self: Editor, text: Text) native "editor_write"
fn editor_write_bytes(self: Editor, bytes: Bytes) native "editor_write"
fn editor_cut(self: Editor, at: Int) native "editor_cut"
fn editor_keep(self: Editor) native "editor_keep"
fn close_editor(file: Editor) fails FileError {
  editor_close(file)
  if file_problem() is Some(why) { fail FileError(name: editor_name(file), why) }
}
fn editor_close(file: Editor) native "close_now"
fn close_writer(file: Writer) fails FileError {
  close_now(file)
  if file_problem() is Some(why) { fail FileError(name: writer_name(file), why) }
}
fn close_now(file: Writer) native "close_now"
fn writer_write(self: Writer, text: Text) native "writer_write"
fn writer_name(self: Writer) -> Text native "writer_name"
fn files_read(self: Files, name: Text) -> Option<Text> native "files_read"
fn files_write(self: Files, name: Text, text: Text) native "files_write"
fn file_problem() -> Option<Text> native "file_problem"
fn mock_files(files: Map<Text, Text> = [:], full: Bool = false) -> Files native "mock_files o"

fn Settings.words -> List<Text> native "settings_words"
fn Settings.variable(name: Text) -> Option<Text> native "settings_variable"
fn Settings.system -> System native "settings_system"
fn mock_settings(words: List<Text> = [], variables: Map<Text, Text> = [:], system: System = Linux) -> Settings native "mock_settings oob"

fn mock_random(seed: Int = 1) -> Random native "mock_random"
fn Random.whole(range: Range) -> Int native "random_whole s"
fn Random.bytes(count: Int) -> Bytes native "random_bytes s"
fn Random.id() -> Text native "random_id"
fn Random.pick<T>(from: List<T>) -> Option<T> {
  if from.is_empty() { None } else { from[self.whole(0 until from.count)] }
}
fn Random.shuffled<T>(list: List<T>) -> List<T> {
  var made = list
  for left in 1 until made.count {
    const at = made.count - left
    const other = self.whole(0 to at)
    if made[at] is Some(one) and made[other] is Some(two) {
      made[at] = two
      made[other] = one
    }
  }
  made
}
fn Dice.rolled(range: Range) -> Roll {
  const rolled = dice_rolled(seed: self.seed, range)
  Roll(number: rolled[0] else 0, dice: Dice(rolled[1] else 0))
}
fn dice_rolled(seed: Int, range: Range) -> List<Int> native "dice_rolled s"

fn Request..to(address: Text, method: Text = "GET", headers: Map<Text, Text> = [:], body: Bytes = "".bytes) -> Request { Request(address, method, headers, body) }
fn Request.path -> Text { address_path(self.address) }
fn Request.query -> Map<Text, Text> {
  const parts = address_query(self.address)
  var made: Map<Text, Text> = [:]
  for at, name in parts {
    if at.remainder(2) == 0 { made[name] = parts[at + 1] else "" }
  }
  made
}
fn address_path(address: Text) -> Text native "address_path"
fn address_query(address: Text) -> List<Text> native "address_query"
fn Answer..text(text: Text, kind: Text = "text/plain; charset=utf-8", status: Int = 200) -> Answer { Answer(status, headers: ["content-type": kind], body: text.bytes) }
fn Answer..none() -> Answer { Answer.text(text: "There is nothing here.", status: 404) }

fn no_answer(_: Request) -> Answer { Answer(status: 0, headers: [:], body: "".bytes) }
fn mock_network(answers: Map<Text, Text> = [:], never_answers: List<Text> = [], by: fn(Request) -> Answer = no_answer, services: List<Service> = []) -> Network { new_network(Mocked(answers, never_answers, by, services)) }
fn new_network(answers: Mocked) -> Network native "new_network o"
fn Network.only(address: Text) -> Network native "network_only"
fn Network.asked() -> List<Request> native "network_asked"
fn network_refuses(self: Network, address: Text, line: Bool) -> Option<Text> native "network_refuses"
fn network_mock(self: Network) -> Option<Mocked> native "network_mock"
fn network_note(self: Network, request: Request) native "network_note"
fn network_ask(self: Network, request: Request) -> Option<Answer> native "network_ask"
fn network_download(self: Network, request: Request, into: Writer) -> Option<Answer> native "network_download"
fn network_connect(self: Network, address: Text) -> Option<Connection> native "network_connect"
fn network_serve(self: Network, port: Int, answer: fn(Request) -> Answer, everyone: Bool, largest: Int, at_once: Int) -> Bool native "network_serve s"
fn network_status() -> Option<Int> native "network_status"
fn status_said(status: Int) -> Text native "status_said"
fn never_comes() native "never_comes"

fn may_reach(self: Network, address: Text, line: Bool) fails NetworkError {
  if network_refuses(self, address, line) is Some(why) { fail NetworkError(address, status: None, why) }
}
fn mocked(self: Network, made: Mocked, request: Request) -> Answer fails NetworkError {
  network_note(self, request)
  if made.never_answers.contains(request.address) { never_comes() }
  if made.answers[request.address] is Some(text) { return Answer.text(text) }
  if made.services.find(fn(service) { is_under(address: request.address, at: service.at) }) is Some(service) { return try served(service, request) }
  const by = made.by
  const answer = by(request)
  if answer.status == 0 { fail NetworkError(address: request.address, status: None, why: "nothing answers there") }
  answer
}
fn is_under(address: Text, at: Text) -> Bool {
  address == at or (address.starts_with(at) and (at.ends_with("/") or address.starts_with("{at}/") or address.starts_with("{at}?")))
}
fn service_of<S: Data>(first: S, name: Text, at: Text, answer: fn(kept: Locked<S>, request: Request) -> Answer) -> MockOf<S> {
  const kept = make_locked(start: first, why: "What a mock holds.")
  const answers = fn(request: Request) { answer(kept, request) }
  MockOf(kept, service: Service(name, at, answer: answers, trouble: make_locked(start: Fine, why: "How a mock behaves."), names: [], does: []))
}
fn recording(name: Text, at: Text, keys: List<Text>, held: Text, file: Text) -> Recording {
  const real = recording_now(name)
  const all: List<Exchange> = if real or held == "" { [] } else { exchanges(name, held) }
  const first: List<Int> = []
  const answer = fn(used: Locked<List<Int>>, request: Request) {
    const path = request.address.after(at) else ""
    if real { asked_for_real(request, path, keys) } else { replayed(used, all, name, request, path, file) }
  }
  Recording(it: service_of(first, name, at, answer).service)
}
fn recording_now(name: Text) -> Bool native "recording_now"
fn recording_tells(exchange: Text) native "recording_tells"
fn recording_key(name: Text) -> Option<Text> native "recording_key"
fn recording_net() -> Network native "recording_net"
fn exchanges(name: Text, held: Text) -> List<Exchange> {
  const read: Option<Recorded> = json_read(text: held, names: Exact)
  if read is Some(it) { it.asked } else { bug "recordings/{name}.json is not a recording: {json_where()}: {json_why()}" }
}
fn replayed(used: Locked<List<Int>>, all: List<Exchange>, name: Text, request: Request, path: Text, file: Text) -> Answer {
  const text = bytes_text(request.body)
  var found: Option<Exchange> = None
  for i, one in all {
    if one.method != request.method or one.path != path or one.body != text or (text == None and one.body_bytes != Some(request.body)) { continue }
    found = Some(one)
    if not used.value.contains(i) {
      used.change(fn(all) { all.add(i) })
      break
    }
  }
  if found is Some(one) { return Answer(status: one.status, headers: one.gave, body: kept_bytes(text: one.answer, bytes: one.answer_bytes)) }
  const body = text else "{request.body.count} bytes"
  const asked = "{request.method} {path}  {body}".trimmed()
  bug "the recording {name} does not hold {asked}\ntry: lidra record {file} {name}"
}
fn kept_bytes(text: Option<Text>, bytes: Option<Bytes>) -> Bytes {
  if text is Some(it) { it.bytes } else { bytes else "".bytes }
}
fn asked_for_real(request: Request, path: Text, keys: List<Text>) -> Answer {
  var address = request.address
  var headers = request.headers
  var body = request.body
  for key in keys {
    const value = recording_key(key) else bug "{key} is not set, and this recording needs it. Set it only where lidra record runs."
    const name = "\{{key}\}"
    address = address.replace(each: name, with: value)
    headers = replaced(map: headers, each: name, with: value)
    body = bytes_replace(self: body, each: name, with: value)
  }
  const found = network_ask(self: recording_net(), request: Request(address, method: request.method, headers, body))
  const why = file_problem() else "it did not answer"
  const got = found else bug "{request.address} could not be used: {why}. The recording is as it was."
  const answer = hidden_bytes(from: got.body, keys)
  const gave = hidden_map(from: got.headers, keys)
  const asked = hidden_bytes(from: request.body, keys)
  const sent = bytes_text(asked)
  const said = bytes_text(answer)
  recording_tells(Json.write(Exchange(
    method: request.method,
    path: hidden_text(from: path, keys),
    headers: hidden_map(from: request.headers, keys),
    body: sent,
    body_bytes: if sent == None { Some(asked) } else { None },
    status: got.status,
    gave,
    answer: said,
    answer_bytes: if said == None { Some(answer) } else { None },
  )))
  Answer(status: got.status, headers: gave, body: answer)
}
fn replaced(map: Map<Text, Text>, each: Text, with: Text) -> Map<Text, Text> {
  var made: Map<Text, Text> = [:]
  for key, value in map { made[key] = value.replace(each, with) }
  made
}
fn bytes_replace(self: Bytes, each: Text, with: Text) -> Bytes native "text_replace"
fn hidden_bytes(from: Bytes, keys: List<Text>) -> Bytes {
  var made = from
  for key in keys {
    for form in written_forms(recording_key(key) else "") { made = bytes_replace(self: made, each: form, with: "\{{key}\}") }
  }
  made
}
fn hidden_text(from: Text, keys: List<Text>) -> Text { bytes_text(hidden_bytes(from: from.bytes, keys)) else "" }
fn hidden_map(from: Map<Text, Text>, keys: List<Text>) -> Map<Text, Text> {
  var made: Map<Text, Text> = [:]
  for key, value in from {
    if not ["cookie", "set-cookie", "cookie2", "set-cookie2", "authorization", "proxy-authorization"].contains(key.lowercase()) { made[key] = hidden_text(from: value, keys) }
  }
  made
}
fn written_forms(value: Text) -> List<Text> {
  const quoted = value.replace(each: "\\", with: "\\\\").replace(each: "\"", with: "\\\"")
  [value, quoted, quoted.replace(each: "/", with: "\\/")].filter(fn(it) { it != "" })
}
fn saved_text(name: Text, held: Text, there: Bool, file: Text) -> Text {
  if not there { bug "there is no saved result called {name}\ntry: lidra test {file} --save {name}" }
  held
}
fn as_saved(got: Text, name: Text, held: Text, there: Bool, file: Text) -> Bool {
  if saving_now(name) {
    saving_tells(got)
    return true
  }
  const old = saved_text(name, held, there, file)
  if old != got and old != "{got}\n" { unlike_saved(name, got, old) }
  true
}
fn saving_now(name: Text) -> Bool native "saving_now"
fn saving_tells(got: Text) native "saving_tells"
fn unlike_saved(name: Text, got: Text, old: Text) native "unlike_saved"
fn like_recording(service: Service, recording: Text, held: Text) {
  const answer = service.answer
  const name = service.name
  for one in exchanges(name: recording, held) {
    const what = "{one.method} {one.path}"
    const made = answer(Request(address: "{service.at}{one.path}", method: one.method, headers: one.headers, body: kept_bytes(text: one.body, bytes: one.body_bytes)))
    if made.status != one.status { bug "{name} is not like the recording {recording}: {what} was answered with status {one.status}, and {name} gives {made.status}" }
    const real = kept_bytes(text: one.answer, bytes: one.answer_bytes)
    if unlike_body(real, ours: made.body, name) is Some(why) { bug "{name} is not like the recording {recording}: in the answer to {what}, {why}" }
  }
}
fn unlike_body(real: Bytes, ours: Bytes, name: Text) -> Option<Text> {
  if body_json(real) is Some(theirs) {
    if body_json(ours) is Some(mine) { return unlike(real: theirs, ours: mine, at: "", name) }
  }
  const theirs = body_said(real)
  const mine = body_said(ours)
  if theirs == mine { None } else { Some("the whole is {theirs}, and {name} gives {mine}") }
}
fn body_json(body: Bytes) -> Option<Json> {
  const text = bytes_text(body) else return None
  json_read(text, names: Exact)
}
fn body_said(body: Bytes) -> Text {
  if body.is_empty() { return "nothing" }
  if body_json(body) is Some(it) { json_said(it) } else { "plain text" }
}
fn json_said(json: Json) -> Text {
  match json {
    Null => "null"
    Flag(_) => "true or false"
    Number(_) => "a number"
    Words(_) => "a text"
    Items(_) => "a list"
    Fields(_) => "a record"
  }
}
recursive fn unlike(real: Json, ours: Json, at: Text, name: Text) -> Option<Text> ends "At a value that holds no other." {
  if real is Items(theirs) {
    if ours is Items(mine) {
      for i, one in theirs {
        if mine[i] is Some(other) {
          if unlike(real: one, ours: other, at: "{at}[{i}]", name) is Some(why) { return Some(why) }
        }
      }
      return None
    }
  }
  if real is Fields(theirs) {
    if ours is Fields(mine) {
      const before = if at == "" { "" } else { "{at}." }
      for key, one in theirs {
        const other = mine[key] else return Some("{before}{key} is there, and {name} gives none")
        if unlike(real: one, ours: other, at: "{before}{key}", name) is Some(why) { return Some(why) }
      }
      for key in mine.keys() {
        if not theirs.contains(key) { return Some("there is no {before}{key}, and {name} gives one") }
      }
      return None
    }
  }
  const theirs = json_said(real)
  const mine = json_said(ours)
  const where = if at == "" { "the whole" } else { at }
  if theirs == mine { None } else { Some("{where} is {theirs}, and {name} gives {mine}") }
}
fn library_of<S: Data>(first: S, name: Text, names: List<Text>, does: List<fn(kept: Locked<S>, given: List<Text>) -> Text>) -> MockOf<S> {
  const kept = make_locked(start: first, why: "What a mock holds.")
  const acts = does.map(fn(act) { fn(given: List<Text>) { act(kept, given) } })
  MockOf(kept, service: Service(name, at: "", answer: no_answer, trouble: make_locked(start: Fine, why: "How a mock behaves."), names, does: acts))
}
fn swap_library(library: Text, mock: Service) { stand_in(library, by: fn(name: Text, given: List<Text>) { stood(mock, library, name, given) }) }
fn stand_in(library: Text, by: fn(name: Text, given: List<Text>) -> Text) native "stand_in bo"
fn stood_in(library: Text) -> Bool native "stood_in"
fn ask_mock(library: Text, name: Text, given: List<Text>) -> Text native "ask_mock boo"
fn stand_fault() -> Text native "stand_fault"
fn stand_lost(why: Text) native "stand_lost"
fn stood(mock: Service, library: Text, name: Text, given: List<Text>) -> Text {
  const with = given.join(", ")
  const which = library.after(" ") else library
  const asked = stand_asked(name: mock.name, what: "{name}({with})")
  match mock.trouble.value {
    Broken => {
      stand_went(asked, how: "failed, did nothing")
      stand_lost("the mock is broken")
      ""
    }
    Down => {
      stand_went(asked, how: "crashed")
      stand_lost("it was stopped while {which} ran {name}")
      ""
    }
    Silent => {
      stand_went(asked, how: "never answered")
      never_comes()
      ""
    }
    AnswerLost => {
      const _ = stand_does(mock, name, given)
      stand_went(asked, how: "did it, answer lost")
      never_comes()
      ""
    }
    Slow(by) => {
      const made = stand_does(mock, name, given)
      stand_went(asked, how: "{made}, after {by.value} seconds")
      mock_clock().wait(by)
      made
    }
    Fine => {
      const made = stand_does(mock, name, given)
      stand_went(asked, how: made)
      made
    }
  }
}
fn stand_does(mock: Service, name: Text, given: List<Text>) -> Text {
  for i, known in mock.names {
    if known == name and mock.does[i] is Some(act) { return act(given) }
  }
  bug "{mock.name} has no action {name}, and the program called it."
}
fn stand_one(given: List<Text>, place: Int) -> Text { given[place] else "" }
fn stand_part<T: Data>(given: List<Text>, place: Int) -> T { far_take(stand_one(given, place)) else bug "A mock was given {stand_one(given, place)}, which is not what its action takes." }
fn stand_maybe<T: Data>(given: List<Text>, place: Int) -> Option<T> { if stand_has(given, place) { Some(stand_part(given, place)) } else { None } }
fn stand_has(given: List<Text>, place: Int) -> Bool { stand_one(given, place) != "\{\"$none\":1\}" and stand_one(given, place) != "null" }
fn stand_calls<T: Data>(given: List<Text>, place: Int, with: List<Text>) -> T { stand_part(given: [far_call_back(run: stand_one(given, place), given: with.join("\t"))], place: 0) }
fn stand_tells(given: List<Text>, place: Int, with: List<Text>) { const _ = far_call_back(run: stand_one(given, place), given: with.join("\t")) }
fn far_call_back(run: Text, given: Text) -> Text native "far_call_back bo"
fn stand_any(value: Text) -> Text native "stand_any"
fn far_mocked(library: Text, name: Text, given: List<Text>) -> FarTried {
  const answer = ask_mock(library, name, given)
  FarTried(answer, fault: FarFault(name: "", code: "", said: if answer == "" { stand_fault() } else { "" }, trace: "", about: "", kinds: ""))
}
fn far_any(it: Held) -> Text native "far_any"
fn far_made_up() -> Held { far_made(number: 0, born: -1, freed: "") }
fn c_made_up() -> CHeld native "cc_made_up"
fn c_mocked<T: Data>(answer: Text) -> T { far_take(answer) else bug "A mock gave {answer}, which is not what this gives."
}
fn Service.becomes(trouble: Trouble) { put_locked(shared: self.trouble, value: trouble) }
fn stand_asked(name: Text, what: Text) -> Int native "stand_asked"
fn stand_went(asked: Int, how: Text) native "stand_went"
fn put_locked<T: Data>(shared: Locked<T>, value: T) native "locked_put bo s"
fn served(service: Service, request: Request) -> Answer fails NetworkError {
  const body = bytes_text(request.body) else "{request.body.count} bytes"
  const asked = stand_asked(name: service.name, what: "{request.method} {request.path}  {body}")
  const answer = service.answer
  match service.trouble.value {
    Broken => {
      stand_went(asked, how: "500, did nothing")
      Answer.text(text: "The service is broken.", status: 500)
    }
    Down => {
      stand_went(asked, how: "could not be reached")
      fail NetworkError(address: request.address, status: None, why: "nothing answers there")
    }
    Silent => {
      stand_went(asked, how: "never answered")
      never_comes()
      answer(request)
    }
    AnswerLost => {
      const _ = answer(request)
      stand_went(asked, how: "took it, answer lost")
      never_comes()
      answer(request)
    }
    Slow(by) => {
      const made = answer(request)
      stand_went(asked, how: "{made.status}, after {by.value} seconds")
      mock_clock().wait(by)
      made
    }
    Fine => {
      const made = answer(request)
      stand_went(asked, how: "{made.status}")
      made
    }
  }
}
fn Network.ask(request: Request) -> Answer fails NetworkError {
  try may_reach(self, address: request.address, line: false)
  match network_mock(self) {
    Some(made) => try mocked(self, made, request)
    None => network_ask(self, request) else fail NetworkError(address: request.address, status: network_status(), why: file_problem() else "")
  }
}
fn went_well(answer: Answer, address: Text) fails NetworkError {
  if answer.status < 200 or answer.status > 299 { fail NetworkError(address, status: Some(answer.status), why: status_said(answer.status)) }
}
fn text_of_answer(answer: Answer, address: Text) -> Text fails NetworkError {
  try went_well(answer, address)
  bytes_text(answer.body) else fail NetworkError(address, status: Some(answer.status), why: "it is not UTF-8 text")
}
fn Network.get(address: Text) -> Text fails NetworkError { try text_of_answer(answer: self.ask(Request.to(address)), address) }
fn Network.post(address: Text, body: Text, kind: Text = "text/plain; charset=utf-8") -> Text fails NetworkError {
  try text_of_answer(answer: self.ask(Request.to(address, method: "POST", headers: ["Content-Type": kind], body: body.bytes)), address)
}
fn Network.download(address: Text, into: Writer) fails NetworkError, FileError {
  try may_reach(self, address, line: false)
  const request = Request.to(address)
  match network_mock(self) {
    Some(made) => {
      const answer = try mocked(self, made, request)
      try went_well(answer, address)
      try into.write_bytes(answer.body)
    }
    None => {
      const answer = network_download(self, request, into)
      if answer is None and file_problem_there() { fail FileError(name: writer_name(into), why: file_problem() else "") }
      try went_well(answer: answer else fail NetworkError(address, status: network_status(), why: file_problem() else ""), address)
    }
  }
}
fn Network.connect(address: Text) -> Connection fails NetworkError {
  try may_reach(self, address, line: true)
  match network_mock(self) {
    Some(made) => mock_line(self, address, told: (try text_of_answer(answer: mocked(self, made, request: Request.to(address)), address)).lines())
    None => network_connect(self, address) else fail NetworkError(address, status: network_status(), why: file_problem() else "")
  }
}
fn mock_line(self: Network, address: Text, told: List<Text>) -> Connection native "mock_line"
fn close_connection(line: Connection) native "close_now"
fn connection_send(self: Connection, text: Text) -> Bool native "connection_send"
fn connection_address(self: Connection) -> Text native "connection_address"
fn messages_from(messages: Messages) -> Connection native "messages_from"
fn message_next(messages: Messages) -> Option<Text> native "message_next"
fn Connection.send(text: Text) fails NetworkError {
  if not connection_send(self, text) { fail NetworkError(address: connection_address(self), status: network_status(), why: file_problem() else "") }
}
fn Connection.messages() -> Messages native "connection_messages o"
fn next_messages(messages: Messages) -> Option<Text> fails NetworkError {
  const message = message_next(messages)
  if file_problem() is Some(why) { fail NetworkError(address: connection_address(messages_from(messages)), status: None, why) }
  message
}
fn Network.serve(port: Int, answer: fn(Request) -> Answer, to: Reach = ThisMachine, largest: Int = 10000000, at_once: Int = 64) fails NetworkError {
  if not network_serve(self, port, answer, everyone: to == Everyone, largest, at_once) { fail NetworkError(address: "port {port}", status: network_status(), why: file_problem() else "") }
}

fn mock_programs(answers: Map<Text, Ran> = [:]) -> Programs native "mock_programs o"
fn Programs.only(name: Text) -> Programs native "programs_only"
fn Programs.run(name: Text, words: List<Text> = [], typed: Text = "") -> Ran fails ProgramError {
  programs_run(self, name, words, typed) else fail ProgramError(name, why: file_problem() else "")
}
fn programs_run(self: Programs, name: Text, words: List<Text>, typed: Text) -> Option<Ran> native "programs_run"
fn Programs.start(name: Text, words: List<Text> = []) -> Running fails ProgramError {
  programs_start(self, name, words) else fail ProgramError(name, why: file_problem() else "")
}
fn programs_start(self: Programs, name: Text, words: List<Text>) -> Option<Running> native "programs_start"
export type Program native
fn Program.do(step: Step) {
  match step {
    Say(line) => program_say(self, line)
    Wait(time) => program_wait(self, time)
    _ => program_press(self, step)
  }
}
fn program_say(self: Program, line: Text) native "program_say bo"
fn program_wait(self: Program, time: Duration) native "program_wait"
fn program_press(self: Program, step: Step) native "program_press bo"
fn Program.shows(line: Text) -> Bool { self.read().contains(line) }
fn Program.read() -> List<Text> native "program_read"
fn Program.ask(request: Request) -> Answer native "program_ask bo"
fn Program.close() native "program_close"
fn Program.ended() -> Option<Ran> native "program_ended"
fn close_running(program: Running) native "close_now"
fn Running.lines() -> Printed native "running_lines o"
fn next_printed(lines: Printed) -> Option<Text> fails ProgramError {
  const line = printed_next(lines)
  if file_problem() is Some(why) { fail ProgramError(name: printed_name(lines), why) }
  line
}
fn printed_next(lines: Printed) -> Option<Text> native "printed_next"
fn printed_name(lines: Printed) -> Text native "printed_name"

fn Decimal.milliseconds -> Duration { Duration(self * 0.001) }
fn Decimal.seconds -> Duration { Duration(self) }
fn Decimal.minutes -> Duration { Duration(self * 60) }
fn Decimal.hours -> Duration { Duration(self * 3600) }
fn Duration.in_seconds() -> Decimal { self.value }
fn Duration.in_minutes() -> Decimal { self.value / 60 }
fn Duration.in_hours() -> Decimal { self.value / 3600 }
fn Duration.whole_seconds() -> Int { whole(self.value) }
fn List<Duration>.sum() -> Duration {
  var total = Duration(0)
  for item in self { total = total + item }
  total
}
fn whole(n: Decimal) -> Int {
  decimal_to_int(n) else bug "That is more seconds than an Int holds."
}

fn days_in(year: Int, month: Int) -> Int {
  if month == 2 {
    if year.remainder(4) == 0 and (year.remainder(100) != 0 or year.remainder(400) == 0) { 29 } else { 28 }
  } else if month == 4 or month == 6 or month == 9 or month == 11 { 30 } else { 31 }
}
fn day_number(date: Date) -> Int { day_of(year: date.year, month: date.month, day: date.day) }
fn day_of(year: Int, month: Int, day: Int) -> Int native "day_of"
fn day_parts(day: Int) -> List<Int> native "day_parts"
fn date_of(day: Int) -> Date {
  if day < -719162 or day > 2932896 { bug "A Date is in a year from 1 to 9999." }
  const parts = day_parts(day)
  sure_date(year: parts[0] else 0, month: parts[1] else 0, day: parts[2] else 0)
}
fn sure_date(year: Int, month: Int, day: Int) -> Date {
  match Date(year, month, day) {
    made => made
    NoSuchDate => bug "A Date is in a year from 1 to 9999."
  }
}
fn Date.days_since(start: Date) -> Int { day_number(self) - day_number(start) }
fn Date.add_days(days: Int) -> Date { date_of(day_number(self) + days) }
fn Date.add_months(months: Int) -> Date {
  const all = self.year * 12 + self.month - 1 + months
  if all < 12 or all >= 120000 { bug "A Date is in a year from 1 to 9999." }
  const year = all.quotient(12)
  const month = all.remainder(12) + 1
  sure_date(year, month, day: least(a: self.day, b: days_in(year, month)))
}
fn Date.add_years(years: Int) -> Date { self.add_months(years * 12) }
fn weekday_place(date: Date) -> Int { (day_number(date) + 770003).remainder(7) }
fn Date.weekday -> Weekday { weekday_at(weekday_place(self)) }
fn weekday_number(day: Weekday) -> Int {
  match day {
    Monday => 0
    Tuesday => 1
    Wednesday => 2
    Thursday => 3
    Friday => 4
    Saturday => 5
    Sunday => 6
  }
}
fn weekday_at(place: Int) -> Weekday {
  match place {
    0 => Monday
    1 => Tuesday
    2 => Wednesday
    3 => Thursday
    4 => Friday
    5 => Saturday
    _ => Sunday
  }
}
fn Weekday.name() -> Text {
  match self {
    Monday => "Monday"
    Tuesday => "Tuesday"
    Wednesday => "Wednesday"
    Thursday => "Thursday"
    Friday => "Friday"
    Saturday => "Saturday"
    Sunday => "Sunday"
  }
}
fn Date.month_name() -> Text {
  const names = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]
  names[self.month - 1] else ""
}

fn Date.add_weeks(weeks: Int) -> Date { self.add_days(weeks * 7) }
fn Date.add_quarters(quarters: Int) -> Date { self.add_months(quarters * 3) }
fn Date.quarter -> Int { (self.month + 2).quotient(3) }
fn Date.day_of_year -> Int { day_number(self) - day_of(year: self.year, month: 1, day: 1) + 1 }
fn Date.is_weekend() -> Bool { weekday_place(self) > 4 }
fn Date.start_of(part: CalendarPart, week_starts: Weekday = Monday) -> Date {
  match part {
    Week => self.add_days(0 - (weekday_place(self) - weekday_number(week_starts) + 7).remainder(7))
    Month => sure_date(year: self.year, month: self.month, day: 1)
    Quarter => sure_date(year: self.year, month: self.quarter * 3 - 2, day: 1)
    Year => sure_date(year: self.year, month: 1, day: 1)
  }
}
fn Date.end_of(part: CalendarPart, week_starts: Weekday = Monday) -> Date {
  match part {
    Week => self.start_of(Week, week_starts: week_starts).add_days(6)
    Month => month_end(year: self.year, month: self.month)
    Quarter => month_end(year: self.year, month: self.quarter * 3)
    Year => sure_date(year: self.year, month: 12, day: 31)
  }
}
fn month_end(year: Int, month: Int) -> Date { sure_date(year, month, day: days_in(year, month)) }
fn Date.next(day: Weekday) -> Date { self.add_days(7 - (weekday_place(self) - weekday_number(day) + 7).remainder(7)) }
fn Date.previous(day: Weekday) -> Date { self.add_days(0 - 7 + (weekday_number(day) - weekday_place(self) + 7).remainder(7)) }
fn Date.add_working_days(days: Int, holidays: List<Date> = []) -> Date {
  const step = if days < 0 { -1 } else { 1 }
  var left = days
  var date = self
  while left != 0 {
    date = date.add_days(step)
    if not date.is_weekend() and not holidays.contains(date) { left = left - step }
  }
  date
}
fn Date.days_until(other: Date) -> Int { day_number(other) - day_number(self) }
fn Date.weeks_until(other: Date) -> Int { self.days_until(other).quotient(7) }
fn Date.months_until(other: Date) -> Int {
  const months = (other.year - self.year) * 12 + other.month - self.month
  const last = days_in(year: other.year, month: other.month)
  const day = least(a: self.day, b: last)
  if months > 0 and day > other.day { months - 1 } else if months < 0 and day < other.day { months + 1 } else { months }
}
fn Date.years_until(other: Date) -> Int { self.months_until(other).quotient(12) }
fn Date.period_until(other: Date) -> Period {
  const months = self.months_until(other)
  Period(years: months.quotient(12), months: months.remainder(12), days: self.add_months(months).days_until(other))
}
fn date_plus(date: Date, by: Period) -> Date { date.add_months(by.years * 12 + by.months).add_days(by.days) }
fn date_minus(date: Date, by: Period) -> Date { date.add_months(0 - by.years * 12 - by.months).add_days(0 - by.days) }
fn counted(n: Int, one: Text) -> Text { if n == 1 or n == -1 { "{n} {one}" } else { "{n} {one}s" } }
fn Period.to_text() -> Text {
  const all = [counted(n: self.years, one: "year"), counted(n: self.months, one: "month"), counted(n: self.days, one: "day")]
  const some = all.filter(fn(it) { not it.starts_with("0 ") })
  if some.is_empty() { "0 days" } else { some.join(", ") }
}
fn Date.compared_to(other: Date) -> Text {
  const days = other.days_until(self)
  const size = if days < 0 { 0 - days } else { days }
  const months = other.months_until(self)
  const whole = if months < 0 { 0 - months } else { months }
  if days == 0 { return "today" }
  if days == 1 { return "tomorrow" }
  if days == -1 { return "yesterday" }
  const far = if size < 14 { "{size} days" } else if whole < 2 { "{size.quotient(7)} weeks" } else if whole < 24 { "{whole} months" } else { "{whole.quotient(12)} years" }
  if days < 0 { "{far} ago" } else { "in {far}" }
}
fn Date.up_to(finish: Date) -> DateRange { DateRange(start: self, finish: finish) }
fn DateRange.count -> Int {
  const days = self.start.days_until(self.finish) + 1
  if days < 0 { 0 } else { days }
}
fn DateRange.contains(date: Date) -> Bool { date >= self.start and date <= self.finish }
fn DateRange.overlaps(other: DateRange) -> Bool {
  self.count > 0 and other.count > 0 and self.start <= other.finish and other.start <= self.finish
}
fn DateRange.days() -> List<Date> {
  var days: List<Date> = []
  for place in 0 until self.count { days = days.add(self.start.add_days(place)) }
  days
}
fn sure_month(year: Int, month: Int) -> YearMonth {
  match YearMonth(year, month) {
    made => made
    NoSuchMonth => bug "A YearMonth is in a year from 1 to 9999."
  }
}
fn Date.year_month() -> YearMonth { sure_month(year: self.year, month: self.month) }
fn YearMonth.first_day() -> Date { sure_date(year: self.year, month: self.month, day: 1) }
fn YearMonth.last_day() -> Date { month_end(year: self.year, month: self.month) }
fn YearMonth.add_months(months: Int) -> YearMonth { self.first_day().add_months(months).year_month() }
fn Date.month_day() -> MonthDay {
  match MonthDay(month: self.month, day: self.day) {
    made => made
    NoSuchDay => bug "A Date has a day of a month."
  }
}
fn MonthDay.in_year(year: Int) -> Date { sure_date(year, month: self.month, day: least(a: self.day, b: days_in(year, month: self.month))) }
fn first_monday(year: Int) -> Int {
  const fourth = day_of(year, month: 1, day: 4)
  fourth - (fourth + 770003).remainder(7)
}
fn weeks_in(year: Int) -> Int { (first_monday(year + 1) - first_monday(year)).quotient(7) }
fn Date.year_week() -> YearWeek {
  const thursday = date_of(day_number(self) - weekday_place(self) + 3)
  match YearWeek(year: thursday.year, week: (thursday.day_of_year - 1).quotient(7) + 1) {
    made => made
    NoSuchWeek => bug "Every Date is in a week."
  }
}
fn YearWeek.day(day: Weekday) -> Date { date_of(first_monday(self.year) + self.week * 7 - 7 + weekday_number(day)) }

fn Zone.name -> Text native "zone_name"
fn Zone..utc -> Zone native "zone_utc"
fn Zone..fixed(hours: Int, minutes: Int = 0) -> Zone native "zone_fixed s"
fn zone_gap(zone: Zone, moment: Int) -> Int native "zone_gap"
fn zone_moment(zone: Zone, local: Int) -> Int native "zone_moment"
fn Time.at(zone: Zone) -> LocalTime {
  const second = whole(self.value.floor())
  const local = second + zone_gap(zone, moment: second)
  local_of(local, part: self.value - second)
}
fn Time.in_zone(zone: Zone) -> ZonedTime { ZonedTime(time: self, zone: zone) }
fn ZonedTime.local() -> LocalTime { self.time.at(self.zone) }
fn gap_of(it: ZonedTime) -> Int { zone_gap(zone: it.zone, moment: whole(it.time.value.floor())) }
fn Time.rounded(to: Duration) -> Time {
  if to.value <= 0 { bug "A moment is rounded to a length of time above 0." }
  const day = (self.value / 86400).floor() * 86400
  const steps = match (self.value - day) / to.value {
    steps => (steps + 0.5).floor()
    DivideByZero => 0
  }
  Time(day + steps * to.value)
}
fn Time..from_unix(seconds: Decimal) -> Time { Time(seconds) }
fn Time.unix_seconds() -> Int { whole(self.value.floor()) }
fn local_of(local: Int, part: Decimal) -> LocalTime {
  const of_day = (local.remainder(86400) + 86400).remainder(86400)
  LocalTime(
    date: date_of((local - of_day).quotient(86400)),
    time: match TimeOfDay(hour: of_day.quotient(3600), minute: of_day.quotient(60).remainder(60), second: of_day.remainder(60) + part) {
      made => made
      NoSuchTime => bug "A second of a day is on every clock."
    },
  )
}
fn LocalTime.at(zone: Zone) -> Time {
  const second = self.time.second.floor()
  const local = day_number(self.date) * 86400 + self.time.hour * 3600 + self.time.minute * 60 + whole(second)
  Time(zone_moment(zone, local) + (self.time.second - second))
}

fn long(n: Int, count: Int) -> Text { n.to_text().padded(to: count, with: "0") }
fn digits(text: Text, count: Int) -> Option<Int> {
  if text.is_digit() and text.characters.count == count { scan_int(text) } else { None }
}
fn form_write(form: Text, slots: List<Int>, zone: Text) -> Text native "form_write"
fn form_read(form: Text, text: Text) -> List<Int> native "form_read"
fn no_time() -> TimeOfDay { sure_time(hour: 0, minute: 0, second: 0) }
fn sure_time(hour: Int, minute: Int, second: Decimal) -> TimeOfDay {
  match TimeOfDay(hour, minute, second) {
    made => made
    NoSuchTime => bug "This is on every clock."
  }
}
fn sample_day() -> Date { sure_date(year: 2027, month: 1, day: 5) }
fn sample_time() -> TimeOfDay { sure_time(hour: 9, minute: 30, second: 0) }
fn date_slots(date: Date) -> List<Int> {
  const week = date.year_week()
  [date.year, date.month, date.day, weekday_place(date), week.year, week.week, date.quarter, date.day_of_year]
}
fn in_form(form: Text, date: Date, time: TimeOfDay, gap: Int, zone: Text) -> Text {
  const second = whole(time.second.floor())
  const part = whole(((time.second - second) * 1000).floor())
  form_write(form, slots: date_slots(date).joined([time.hour, time.minute, second, part, gap]), zone)
}
fn slot(slots: List<Int>, place: Int) -> Option<Int> {
  const found = slots[place] else return None
  if found == -1000000 { None } else { Some(found) }
}
fn date_in(slots: List<Int>) -> Option<Date> {
  const date = if slot(slots, place: 1) is Some(month) and slot(slots, place: 2) is Some(day) and slot(slots, place: 0) is Some(year) {
    match Date(year, month, day) {
      made => made
      NoSuchDate => return None
    }
  } else if slot(slots, place: 7) is Some(day) and slot(slots, place: 0) is Some(year) {
    if year < 1 or day < 1 or day > 366 { return None }
    sure_date(year, month: 1, day: 1).add_days(day - 1)
  } else if slot(slots, place: 4) is Some(year) and slot(slots, place: 5) is Some(week) and slot(slots, place: 3) is Some(day) {
    match YearWeek(year, week) {
      made => made.day(weekday_at(day))
      NoSuchWeek => return None
    }
  } else { return None }
  for place, is_there in date_slots(date) {
    if slot(slots, place) is Some(given) and given != is_there { return None }
  }
  Some(date)
}
fn time_in(slots: List<Int>) -> Option<TimeOfDay> {
  const hour = slot(slots, place: 8) else return None
  const second = (slot(slots, place: 10) else 0) + (slot(slots, place: 11) else 0) * 0.001
  match TimeOfDay(hour, minute: slot(slots, place: 9) else 0, second) {
    made => Some(made)
    NoSuchTime => None
  }
}
fn local_in(slots: List<Int>) -> Option<LocalTime> {
  if date_in(slots) is Some(date) and time_in(slots) is Some(time) { Some(LocalTime(date, time)) } else { None }
}
fn YearMonth.to_text() -> Text { say_year_month(self) }
fn YearMonth..read(text: Text) -> YearMonth fails NotADate { scan_year_month(text) else fail NotADate(text, like: "2027-01") }
fn say_year_month(it: YearMonth) -> Text { "{long(n: it.year, count: 4)}-{long(n: it.month, count: 2)}" }
fn scan_year_month(text: Text) -> Option<YearMonth> { if scan_date("{text}-01") is Some(it) { Some(it.year_month()) } else { None } }
fn MonthDay.to_text() -> Text { say_month_day(self) }
fn MonthDay..read(text: Text) -> MonthDay fails NotADate { scan_month_day(text) else fail NotADate(text, like: "01-05") }
fn say_month_day(it: MonthDay) -> Text { "{long(n: it.month, count: 2)}-{long(n: it.day, count: 2)}" }
fn scan_month_day(text: Text) -> Option<MonthDay> { if scan_date("2000-{text}") is Some(it) { Some(it.month_day()) } else { None } }
fn YearWeek.to_text() -> Text { say_year_week(self) }
fn YearWeek..read(text: Text) -> YearWeek fails NotADate { scan_year_week(text) else fail NotADate(text, like: "2027-W01") }
fn say_year_week(it: YearWeek) -> Text { "{long(n: it.year, count: 4)}-W{long(n: it.week, count: 2)}" }
fn scan_year_week(text: Text) -> Option<YearWeek> {
  if digits(text: text.before("-W") else "", count: 4) is Some(year) and digits(text: text.after("-W") else "", count: 2) is Some(week) {
    match YearWeek(year, week) {
      made => Some(made)
      NoSuchWeek => None
    }
  } else { None }
}
fn ZonedTime.to_text(as: Text = "") -> Text {
  const local = self.local()
  if as == "" { [say_local(local), in_form(form: "offset", date: local.date, time: local.time, gap: gap_of(self), zone: "")].join("") } else { in_form(form: as, date: local.date, time: local.time, gap: gap_of(self), zone: self.zone.name) }
}
fn ZonedTime..read(text: Text, as: Text = "") -> ZonedTime fails NotATime {
  if as == "" {
    const time = scan_moment(text) else fail NotATime(text, like: "2027-01-05T09:30:00+01:00")
    return time.in_zone(zone_of_gap(end_gap(text) else 0))
  }
  const slots = form_read(form: as, text: text)
  const gap = slot(slots, place: 12) else 0
  if local_in(slots) is Some(it) { (it.at(Zone.utc) - Duration(gap)).in_zone(zone_of_gap(gap)) } else { fail NotATime(text, like: in_form(form: as, date: sample_day(), time: sample_time(), gap: 3600, zone: "")) }
}
fn zone_of_gap(seconds: Int) -> Zone { Zone.fixed(hours: seconds.quotient(3600), minutes: seconds.remainder(3600).quotient(60)) }
fn Date.to_text(as: Text = "") -> Text { if as == "" { say_date(self) } else { in_form(form: as, date: self, time: no_time(), gap: 0, zone: "") } }
fn say_date(self: Date) -> Text { "{long(n: self.year, count: 4)}-{long(n: self.month, count: 2)}-{long(n: self.day, count: 2)}" }
fn Date..read(text: Text, as: Text = "") -> Date fails NotADate {
  if as == "" { return scan_date(text) else fail NotADate(text, like: "2027-01-05") }
  date_in(form_read(form: as, text: text)) else fail NotADate(text, like: in_form(form: as, date: sample_day(), time: no_time(), gap: 0, zone: ""))
}
fn scan_date(text: Text) -> Option<Date> {
  const parts = text.split("-")
  if parts.count == 3 and digits(text: parts[0] else "", count: 4) is Some(year) and digits(text: parts[1] else "", count: 2) is Some(month) and digits(text: parts[2] else "", count: 2) is Some(day) {
    match Date(year, month, day) {
      made => Some(made)
      NoSuchDate => None
    }
  } else { None }
}
fn TimeOfDay.to_text(as: Text = "") -> Text { if as == "" { say_time(self) } else { in_form(form: as, date: sample_day(), time: self, gap: 0, zone: "") } }
fn say_time(self: TimeOfDay) -> Text {
  const before = if self.second < 10 { "0" } else { "" }
  "{long(n: self.hour, count: 2)}:{long(n: self.minute, count: 2)}:{before}{self.second}"
}
fn TimeOfDay..read(text: Text, as: Text = "") -> TimeOfDay fails NotATime {
  if as == "" { return scan_time(text) else fail NotATime(text, like: "09:30:00") }
  time_in(form_read(form: as, text: text)) else fail NotATime(text, like: in_form(form: as, date: sample_day(), time: sample_time(), gap: 0, zone: ""))
}
fn scan_time(text: Text) -> Option<TimeOfDay> {
  const parts = text.split(":")
  if parts.count == 3 and digits(text: parts[0] else "", count: 2) is Some(hour) and digits(text: parts[1] else "", count: 2) is Some(minute) and scan_second(parts[2] else "") is Some(second) {
    match TimeOfDay(hour, minute, second) {
      made => Some(made)
      NoSuchTime => None
    }
  } else { None }
}
fn scan_second(text: Text) -> Option<Decimal> {
  const whole = text.before(".") else text
  if digits(text: whole, count: 2) is None { return None }
  if text.after(".") is Some(part) and not part.is_digit() { return None }
  scan_decimal(text)
}
fn LocalTime.to_text(as: Text = "") -> Text { if as == "" { say_local(self) } else { in_form(form: as, date: self.date, time: self.time, gap: 0, zone: "") } }
fn say_local(self: LocalTime) -> Text { "{say_date(self.date)}T{say_time(self.time)}" }
fn LocalTime..read(text: Text, as: Text = "") -> LocalTime fails NotATime {
  if as == "" { return scan_local(text) else fail NotATime(text, like: "2027-01-05T09:30:00") }
  local_in(form_read(form: as, text: text)) else fail NotATime(text, like: in_form(form: as, date: sample_day(), time: sample_time(), gap: 0, zone: ""))
}
fn scan_local(text: Text) -> Option<LocalTime> {
  if scan_date(text.before("T") else "") is Some(date) and scan_time(text.after("T") else "") is Some(time) { Some(LocalTime(date, time)) } else { None }
}
fn Time.to_text() -> Text { say_moment(self) }
fn say_moment(self: Time) -> Text { "{say_local(self.at(Zone.utc))}Z" }
fn Time..read(text: Text) -> Time fails NotATime { scan_moment(text) else fail NotATime(text, like: "2027-01-05T09:30:00Z") }
fn scan_moment(text: Text) -> Option<Time> {
  if text.ends_with("Z") { return moment_of(local: text.before("Z") else "", gap: 0) }
  const time = text.after("T") else ""
  const gap = end_gap(text) else return None
  const local = [text.before("T") else "", time.before(if time.contains("+") { "+" } else { "-" }) else ""].join("T")
  moment_of(local, gap)
}
fn end_gap(text: Text) -> Option<Int> {
  if text.ends_with("Z") { return Some(0) }
  const time = text.after("T") else ""
  const sign = if time.contains("+") { "+" } else { "-" }
  const after = time.after(sign) else ""
  const gap = scan_time("{after}:00") else return None
  const seconds = gap.hour * 3600 + gap.minute * 60
  Some(if sign == "+" { seconds } else { 0 - seconds })
}
fn moment_of(local: Text, gap: Int) -> Option<Time> {
  if scan_local(local) is Some(it) { Some(it.at(Zone.utc) - Duration(gap)) } else { None }
}

fn Json..write<T: Data>(value: T, tidy: Bool = false, names: Names = Exact) -> Text native "json_write bbb s"
fn Json..read<T: Data>(text: Text, names: Names = Exact) -> T fails BadJson {
  json_read(text, names) else fail BadJson(at: json_where(), why: json_why())
}
fn Json..read_part<T: Data>(from: Json, names: Names = Exact) -> T fails BadJson { try Json.read(text: Json.write(from), names: names) }
fn json_read<T: Data>(text: Text, names: Names) -> Option<T> native "json_read"
fn json_where() -> Text native "json_where"
fn json_why() -> Text native "json_why"
fn far_value<T: Sent>(value: T) -> Text native "far_value s"
fn far_maybe<T: Sent>(value: Option<T>) -> Text { if value is Some(it) { far_value(it) } else { "\{\"$none\":1\}" } }
fn far_option<T: Sent>(name: Text, value: Option<T>) -> Text { if value is Some(it) { "\"{name}\":{far_value(it)}" } else { "" } }
fn far_each<T: Sent>(list: List<T>) -> Text { list.map(fn(it) { far_value(it) }).join(",") }
fn far_options(given: List<Text>) -> Text {
  const all = given.filter(fn(it) { it != "" }).join(",")
  "\{{all}\}"
}
fn far_rest(how: Text, exact: Bool, on: Text, given: List<Text>, unsure: Bool = false, more: Text = "") -> Text {
  const whole = if exact { "true" } else { "false" }
  const args = given.filter(fn(it) { it != "" }).join(",")
  const noted = if unsure { "\"unsure\":true," } else { "" }
  "{more}{noted}\"how\":\"{how}\",\"exact\":{whole},\"on\":{on},\"args\":[{args}]"
}
fn far_put(name: Text, value: Text) -> Text { "\"{name}\":{value}" }
fn far_more(named: List<Text>, holds: Bool, pairs: Bool, freed: Text, records: Text, kinds: Text = "") -> Text {
  const held = if holds { "\"holds\":\"{freed}\",\"records\":\"{records}\"," } else { "" }
  const paired = if pairs { "\"pairs\":true," } else { "" }
  "\"named\":{far_options(named)},{held}{paired}{kinds}"
}
fn far_is(fault: FarFault, name: Text) -> Bool { fault.name == name or fault.code == name or fault.kinds.contains(" {name} ") }
fn far_rich<T: Sent>(value: T) -> Text native "far_rich s"
fn far_rich_maybe<T: Sent>(value: Option<T>) -> Text { if value is Some(it) { far_rich(it) } else { "\{\"$none\":1\}" } }
fn far_rich_option<T: Sent>(name: Text, value: Option<T>) -> Text { if value is Some(it) { "\"{name}\":{far_rich(it)}" } else { "" } }
fn far_rich_each<T: Sent>(list: List<T>) -> Text { list.map(fn(it) { far_rich(it) }).join(",") }
fn far_python<T: Sent>(value: T) -> Text native "far_python s"
fn far_python_maybe<T: Sent>(value: Option<T>) -> Text { if value is Some(it) { far_python(it) } else { "\{\"$none\":1\}" } }
fn far_python_option<T: Sent>(name: Text, value: Option<T>) -> Text { if value is Some(it) { "\"{name}\":{far_python(it)}" } else { "" } }
fn far_python_each<T: Sent>(list: List<T>) -> Text { list.map(fn(it) { far_python(it) }).join(",") }
fn far_wants_wide<T: Data>(like: Option<T>) -> Bool native "far_wants_wide"
fn far_try(runs: Text, library: Text, name: Text, rest: Text) -> FarTried {
  if far_ask(runs, library, name, rest) is Some(answer) { return FarTried(answer, fault: FarFault(name: "", code: "", said: "", trace: "", about: "", kinds: "")) }
  const lost = FarFault(name: "", code: "", said: "it failed", trace: "", about: "", kinds: "")
  FarTried(answer: "", fault: json_read(text: far_fault(), names: Exact) else lost)
}
fn js_answer(library: Text, tried: FarTried) -> Text fails JSError {
  const fault = tried.fault
  if tried.answer == "" { fail JSError(library, name: fault.name, code: fault.code, said: fault.said, trace: fault.trace) }
  tried.answer
}
fn python_answer(library: Text, tried: FarTried) -> Text fails PythonError {
  const fault = tried.fault
  if tried.answer == "" { fail PythonError(library, name: fault.name, code: fault.code, said: fault.said, trace: fault.trace) }
  tried.answer
}
fn java_answer(library: Text, tried: FarTried) -> Text fails JavaError {
  const fault = tried.fault
  if tried.answer == "" { fail JavaError(library, name: fault.name, code: fault.code, said: fault.said, trace: fault.trace) }
  tried.answer
}
fn far_ask(runs: Text, library: Text, name: Text, rest: Text) -> Option<Text> native "far_ask"
fn far_fault() -> Text native "far_fault"
fn far_lend<E>(run: fn(Text) -> Text fails E, takes: Text, runs: Text) -> Text native "far_lend"
fn far_lend_maybe<E>(run: Option<fn(Text) -> Text fails E>, takes: Text, runs: Text) -> Text { if run is Some(it) { far_lend(run: it, takes, runs) } else { "\{\"$none\":1\}" } }
fn far_lend_option<E>(name: Text, run: Option<fn(Text) -> Text fails E>, takes: Text, runs: Text) -> Text { if run is Some(it) { "\"{name}\":{far_lend(run: it, takes, runs)}" } else { "" } }
fn far_lend_each<E>(run: List<fn(Text) -> Text fails E>, takes: Text, runs: Text) -> Text { run.map(fn(it) { far_lend(run: it, takes, runs) }).join(",") }
fn far_lend_list<E>(run: List<fn(Text) -> Text fails E>, takes: Text, runs: Text) -> Text { "[{far_lend_each(run, takes, runs)}]" }
fn far_passed<E>(run: fn(Text) -> Text fails E) fails E native "far_passed"
fn far_passed_maybe<E>(run: Option<fn(Text) -> Text fails E>) fails E { if run is Some(it) { try far_passed(it) } }
fn far_part(given: Text, place: Int) -> Text native "far_part"
fn js_read<T: Data>(library: Text, name: Text, answer: Text, mark: Text = "") -> T fails JSError {
  far_take(answer) else fail JSError(library, name: "", code: "", said: far_where(name, at: json_where(), why: json_why(), mark), trace: "")
}
fn python_read<T: Sent>(library: Text, name: Text, answer: Text, mark: Text = "") -> T fails PythonError {
  far_take_rich(answer) else fail PythonError(library, name: "", code: "", said: far_where(name, at: json_where(), why: json_why(), mark), trace: "")
}
fn java_read<T: Sent>(library: Text, name: Text, answer: Text, mark: Text = "") -> T fails JavaError {
  far_take_rich(answer) else fail JavaError(library, name: "", code: "", said: far_where(name, at: json_where(), why: json_why(), mark), trace: "")
}
fn far_take<T: Data>(answer: Text) -> Option<T> native "far_take"
fn far_take_rich<T: Sent>(answer: Text) -> Option<T> native "far_take_rich"
fn far_where(name: Text, at: Text, why: Text, mark: Text) -> Text {
  if at == "the top" { "{name}: {why}{mark}" } else if at.starts_with("[") { "{name}{at}: {why}{mark}" } else { "{name}.{at}: {why}{mark}" }
}
fn Any..read<T: Data>(value: Any) -> T fails WrongKind {
  const mocked = far_any(value.it)
  if mocked != "" { return far_take(mocked) else fail WrongKind(at: json_where(), why: json_why()) }
  const like: Option<T> = None
  const more = if far_wants_wide(like) { "\"wide\":true," } else { "" }
  const tried = far_try(runs: far_home(value.it), library: "", name: "", rest: far_rest(how: "read", exact: true, on: far_held(value.it), given: [], more))
  far_used(value)
  if tried.answer == "" { fail WrongKind(at: "the top", why: tried.fault.said) }
  far_take(tried.answer) else fail WrongKind(at: json_where(), why: json_why())
}
fn js_hold(library: Text, name: Text, answer: Text, freed: Text) -> Held fails JSError {
  const place: List<Int> = try js_read(library, name, answer)
  far_made(number: place[0] else 0, born: place[1] else 0, freed)
}
fn python_hold(library: Text, name: Text, answer: Text, freed: Text) -> Held fails PythonError {
  const place: List<Int> = try python_read(library, name, answer)
  far_made(number: place[0] else 0, born: place[1] else 0, freed)
}
fn java_hold(library: Text, name: Text, answer: Text, freed: Text) -> Held fails JavaError {
  const place: List<Int> = try java_read(library, name, answer)
  far_made(number: place[0] else 0, born: place[1] else 0, freed)
}
fn far_made(number: Int, born: Int, freed: Text) -> Held native "far_made"
fn far_held(it: Held) -> Text native "far_held"
fn far_home(it: Held) -> Text native "far_home"
fn far_used<T>(it: T) { const _ = it }
fn c_start(library: Text, name: Text, place: Int) -> CCall native "cc_start"
fn c_put<T>(call: CCall, value: T) native "cc_put"
fn c_put_text(call: CCall, value: Text) native "cc_put_text"
fn c_put_maybe(call: CCall, value: Option<Text>) native "cc_put_maybe"
fn c_put_bytes(call: CCall, value: Bytes) native "cc_put_bytes"
fn c_put_held(call: CCall, value: CHeld) native "cc_put_held"
fn c_send(call: CCall) -> Bool native "cc_send"
fn c_lend<E>(call: CCall, run: fn(CCall) fails E) native "cc_lend"
fn c_turned(call: CCall) native "cc_turned"
fn c_own_rust(kind: Text) fails RustError native "cc_own"
fn c_own_go(kind: Text) fails GoError native "cc_own"
fn c_passed<E>(run: fn(CCall) fails E) fails E native "cc_passed"
fn c_fault_name(call: CCall) -> Text native "cc_fault_name"
fn c_fault_code(call: CCall) -> Text native "cc_fault_code"
fn c_fault_said(call: CCall) -> Text native "cc_fault_said"
fn c_take<T>(call: CCall) -> T native "cc_take"
fn c_take_text(call: CCall) -> Text native "cc_take_text"
fn c_take_maybe(call: CCall) -> Option<Text> native "cc_take_maybe"
fn c_take_bytes(call: CCall) -> Bytes native "cc_take_bytes"
fn c_take_held(call: CCall, freed: Int) -> CHeld native "cc_take_held"
fn c_shut<T>() -> CShut<T> native "cc_shut"
fn c_among<T>(of: CShut<T>, place: Int) -> Int native "cc_among"
fn c_put_open<T>(call: CCall, value: T, of: CShut<T>) native "cc_put_open"
fn c_take_open<T>(call: CCall, of: CShut<T>) -> T native "cc_take_open"
fn c_is_missing(call: CCall) -> Bool native "cc_is_missing"
fn Json.at(name: Text) -> Json {
  match self {
    Fields(fields) => fields[name] else Null
    _ => Null
  }
}
fn Json.at_place(position: Int) -> Json {
  match self {
    Items(items) => items[position] else Null
    _ => Null
  }
}

fn mock_clock(now: Time = Time(946728000), zone: Zone = Zone.utc) -> Clock native "mock_clock bo"
fn Clock.now() -> Time native "clock_now"
fn Clock.zone() -> Zone native "clock_zone"
fn Clock.today() -> Date { self.now().at(self.zone()).date }
fn Clock.zone_of(name: Text) -> Zone fails NoSuchZone { zone_of(self, name) else fail NoSuchZone(name) }
fn zone_of(self: Clock, name: Text) -> Option<Zone> native "clock_zone_of"
fn Clock.wait(time: Duration) native "clock_wait s"
fn Clock.within<R, E>(limit: Duration, do: fn() -> R fails E) -> R fails TooSlow, E native "clock_within"

fn make_queue<T: Data>(limit: Int) -> Queue<T> native "make_queue s"
fn Queue<T>.put(item: T) native "queue_put bo s"
fn Queue<T>.finish() native "queue_finish"
fn Queue<T>.waiting -> Int native "queue_waiting"

fn make_pool<T>() -> Pool<T> { Pool(count: 0, items: [], links: [], first: -1, last: -1, free: -1) }
fn Pool..place<T>(item: T, shared into: Pool<T>) -> Ref<T> {
  const place = if into.free < 0 { into.items.count } else { into.free }
  const old = into.links[place] else Joint(turn: 1, before: -1, after: -1)
  const link = Joint(turn: old.turn, before: into.last, after: -1)
  if into.free < 0 {
    into.items = into.items.add(Some(item))
    into.links = into.links.add(link)
  } else {
    into.free = old.after
    into.items[place] = Some(item)
    into.links[place] = link
  }
  if into.last < 0 { into.first = place } else { into.links[into.last].after = place }
  into.last = place
  into.count += 1
  Ref(place, turn: link.turn)
}
fn Pool<T>.remove(ref: Ref<T>) -> Pool<T> {
  if self[ref] is None { return self }
  const link = self.links[ref.place] else bug "What was found has a link."
  var left = self
  left.items[ref.place] = None
  left.links[ref.place] = Joint(turn: link.turn + 1, before: -1, after: left.free)
  left.free = ref.place
  left.count -= 1
  if link.before < 0 { left.first = link.after } else { left.links[link.before].after = link.after }
  if link.after < 0 { left.last = link.before } else { left.links[link.after].before = link.before }
  left
}

fn make_locked<T: Data>(start: T, why: Text) -> Locked<T> native "make_locked oo"
fn Locked<T>.value -> T native "locked_value s"
fn Locked<T>.change(by: fn(T) -> T) native "locked_change s"
fn Locked<List<T>>.change_at(place: Int, by: fn(T) -> T) native "locked_list_change s"
fn Locked<Map<K, V>>.change_at(place: K, by: fn(V) -> V) native "locked_map_change s"

fn Int.quotient(by: Int) -> Int fails DivideByZero native "int_div"
fn Int.remainder(by: Int) -> Int fails DivideByZero native "int_rem"
fn Int.power(by: Int) -> Int native "int_power s"
fn Int.bit_and(other: Int) -> Int native "int_and"
fn Int.bit_or(other: Int) -> Int native "int_or"
fn Int.bit_xor(other: Int) -> Int native "int_xor"
fn Int.bit_not() -> Int native "int_not"
fn Int.shift_left(by: Int) -> Int native "int_left s"
fn Int.shift_right(by: Int) -> Int native "int_right s"
fn Int.plus(other: Int) -> Int fails TooBig { int_plus(self, other) else fail TooBig }
fn Int.minus(other: Int) -> Int fails TooBig { int_minus(self, other) else fail TooBig }
fn Int.times(other: Int) -> Int fails TooBig { int_times(self, other) else fail TooBig }
fn int_plus(self: Int, other: Int) -> Option<Int> native "int_plus"
fn int_minus(self: Int, other: Int) -> Option<Int> native "int_minus"
fn int_times(self: Int, other: Int) -> Option<Int> native "int_times"

fn Int.size() -> Int native "int_size s"
fn Int.within(low: Int, high: Int) -> Int native "int_within"
fn Int.to_text(places: Int = 0, grouped: Bool = false, base: Int = 10) -> Text native "int_to_text s"
fn Int..read(text: Text, base: Int) -> Int fails NotANumber {
  scan_int_of(text, base) else fail NotANumber(text.trimmed())
}
fn scan_int_of(text: Text, base: Int) -> Option<Int> native "text_to_int_of s"

export fn saved(name: Text) -> Text { name }
export fn least<T: Ordered>(a: T, b: T) -> T { if b < a { b } else { a } }
export fn rising<T, K: Ordered>(key: fn(T) -> K) -> Rank<T> { rank_by(key, largest_first: false) }
export fn falling<T, K: Ordered>(key: fn(T) -> K) -> Rank<T> { rank_by(key, largest_first: true) }
export fn most<T: Ordered>(a: T, b: T) -> T { if b > a { b } else { a } }

fn Decimal.quotient(by: Decimal) -> Decimal fails DivideByZero native "decimal_div s"
fn Decimal.remainder(by: Decimal) -> Decimal fails DivideByZero native "decimal_rem s"
fn Decimal.round(places: Int) -> Decimal native "decimal_round"
fn Decimal.to_text(places: Int, grouped: Bool = false) -> Text native "decimal_shown"
fn Decimal.floor() -> Decimal native "decimal_floor"
fn Decimal.ceiling() -> Decimal native "decimal_ceiling"
fn Decimal.whole() -> Int fails TooBig { decimal_to_int(self) else fail TooBig }
fn decimal_to_int(self: Decimal) -> Option<Int> native "decimal_to_int"
fn Decimal.size() -> Decimal native "decimal_size"
fn Decimal.within(low: Decimal, high: Decimal) -> Decimal native "decimal_within"
fn Decimal.sqrt() -> Decimal native "decimal_sqrt s"
fn Decimal.plus(other: Decimal) -> Decimal fails TooBig { decimal_plus(self, other) else fail TooBig }
fn Decimal.minus(other: Decimal) -> Decimal fails TooBig { decimal_minus(self, other) else fail TooBig }
fn Decimal.times(other: Decimal) -> Decimal fails TooBig { decimal_times(self, other) else fail TooBig }
fn decimal_plus(self: Decimal, other: Decimal) -> Option<Decimal> native "decimal_plus"
fn decimal_minus(self: Decimal, other: Decimal) -> Option<Decimal> native "decimal_minus"
fn decimal_times(self: Decimal, other: Decimal) -> Option<Decimal> native "decimal_times"

fn Float.round(places: Int) -> Float native "float_round"
fn Float.to_text(places: Int, grouped: Bool = false) -> Text native "float_shown"
fn Float.floor() -> Float native "float_floor"
fn Float.ceiling() -> Float native "float_ceiling"
fn Float.whole() -> Int fails TooBig { float_to_int(self) else fail TooBig }
fn float_to_int(self: Float) -> Option<Int> native "float_to_int"
fn Float.size() -> Float native "float_size"
fn Float.within(low: Float, high: Float) -> Float native "float_within"
fn Float.sqrt() -> Float native "float_sqrt"
fn Float.sin() -> Float native "float_sin"
fn Float.cos() -> Float native "float_cos"
fn Float.tan() -> Float native "float_tan"
fn Float.exp() -> Float native "float_exp"
fn Float.log() -> Float native "float_log"
fn Float..angle(up: Float, across: Float) -> Float native "float_angle"
fn Float.near(other: Float, within: Float) -> Bool native "float_near"

fn Text.characters -> List<Text> native "text_characters"
fn Text.bytes -> Bytes native "text_bytes"
fn Text.lowercase() -> Text native "text_lowercase"
fn Text.uppercase() -> Text native "text_uppercase"
fn Text.words() -> List<Text> native "text_words"
fn Text.lines() -> List<Text> native "text_lines"
fn Text.split(by: Text) -> List<Text> native "text_split"
fn Text.contains(part: Text) -> Bool native "text_contains"
fn Text.starts_with(part: Text) -> Bool native "text_starts_with"
fn Text.ends_with(part: Text) -> Bool native "text_ends_with"
fn Text.is_digit() -> Bool native "text_is_digit"
fn Text.is_letter() -> Bool native "text_is_letter"
fn Text.is_space() -> Bool native "text_is_space"
fn Text.is_empty() -> Bool native "text_is_empty"
fn Text.trimmed() -> Text native "text_trimmed"
fn Text.replace(each: Text, with: Text) -> Text native "text_replace"
fn Text.after(part: Text) -> Option<Text> native "text_after"
fn Text.before(part: Text) -> Option<Text> native "text_before"
fn Text.padded(to: Int, with: Text) -> Text native "text_padded"
fn Text.padded_end(to: Int, with: Text) -> Text native "text_padded_end"

fn Bytes.count -> Int native "bytes_count"
fn Bytes.is_empty() -> Bool { self.count == 0 }
fn Bytes.take(most: Int) -> Bytes native "bytes_take"
fn Bytes.drop(few: Int) -> Bytes native "bytes_drop"
fn Bytes.joined(other: Bytes) -> Bytes native "bytes_joined"
fn Bytes.to_text() -> Text fails NotText { bytes_text(self) else fail NotText }
fn Bytes.to_base64() -> Text native "bytes_to_base64"
fn Bytes.to_hex() -> Text native "bytes_to_hex"
fn Bytes..from_base64(text: Text) -> Bytes fails NotBytes { base64_to_bytes(text) else fail NotBytes }
fn Bytes..from_hex(text: Text) -> Bytes fails NotBytes { hex_to_bytes(text) else fail NotBytes }
fn Bytes..from_list(list: List<Int>) -> Bytes native "bytes_from_list s"
fn Bytes..from_number(number: Int, size: Int, order: ByteOrder) -> Bytes native "bytes_from_number s"
fn Bytes.number(at: Int, size: Int, order: ByteOrder, signed: Bool = false) -> Option<Int> native "bytes_number s"
fn Bytes.sha256() -> Bytes native "bytes_sha256"
fn Bytes.sealed_with(key: Bytes) -> Bytes native "bytes_sealed"
fn bytes_text(self: Bytes) -> Option<Text> native "bytes_text"
fn base64_to_bytes(text: Text) -> Option<Bytes> native "base64_to_bytes"
fn hex_to_bytes(text: Text) -> Option<Bytes> native "hex_to_bytes"

fn List<T>.count -> Int native "list_count"
fn List<T>.is_empty() -> Bool { self.count == 0 }
fn List<T>.first() -> Option<T> { self[0] }
fn List<T>.last() -> Option<T> { self[self.count - 1] }
fn List<T>.add(item: T) -> List<T> native "list_add oo"
fn List<T>.take(most: Int) -> List<T> native "list_take ob"
fn List<T>.drop(few: Int) -> List<T> native "list_drop"
fn List<T>.reversed() -> List<T> native "list_reversed"
fn List<T>.joined(other: List<T>) -> List<T> native "list_joined ob"
fn List<T>.insert(at: Int, item: T) -> List<T> fails NoSuchItem {
  if at < 0 or at > self.count { fail NoSuchItem(at) }
  self.take(at).add(item).joined(self.drop(at))
}
fn List<T>.remove(at: Int) -> List<T> fails NoSuchItem {
  if at < 0 or at >= self.count { fail NoSuchItem(at) }
  self.take(at).joined(self.drop(at + 1))
}
fn List<T>.find<E>(accept: fn(T) -> Bool fails E) -> Option<T> fails E {
  for item in self {
    if try accept(item) { return Some(item) }
  }
  None
}
fn List<T>.place_of(item: T) -> Option<Int> native "list_place_of"
fn List<T>.any<E>(accept: fn(T) -> Bool fails E) -> Bool fails E {
  for item in self {
    if try accept(item) { return true }
  }
  false
}
fn List<T>.all<E>(accept: fn(T) -> Bool fails E) -> Bool fails E {
  for item in self {
    if not (try accept(item)) { return false }
  }
  true
}
fn List<Int>.sum() -> Int native "int_sum s"
fn List<UInt64>.sum() -> UInt64 native "uint_sum s"
fn List<Decimal>.sum() -> Decimal native "decimal_sum s"
fn List<Int8>.sum() -> Int {
  var made: Int = 0
  for item in self { made += item }
  made
}
fn List<Int16>.sum() -> Int {
  var made: Int = 0
  for item in self { made += item }
  made
}
fn List<Int32>.sum() -> Int {
  var made: Int = 0
  for item in self { made += item }
  made
}
fn List<UInt8>.sum() -> Int {
  var made: Int = 0
  for item in self { made += item }
  made
}
fn List<UInt16>.sum() -> Int {
  var made: Int = 0
  for item in self { made += item }
  made
}
fn List<UInt32>.sum() -> Int {
  var made: Int = 0
  for item in self { made += item }
  made
}
fn List<Float>.sum() -> Float {
  var made: Float = 0
  for item in self { made += item }
  made
}
fn List<Float32>.sum() -> Float32 {
  var made: Float32 = 0
  for item in self { made += item }
  made
}
fn List<Float>.largest() -> Option<Float> {
  var best = self[0]
  for item in self {
    if best is Some(held) and item > held { best = Some(item) }
  }
  best
}
fn List<Float>.smallest() -> Option<Float> {
  var best = self[0]
  for item in self {
    if best is Some(held) and item < held { best = Some(item) }
  }
  best
}
fn List<T>.largest<T: Ordered>() -> Option<T> {
  var best = self[0]
  for item in self {
    if best is Some(held) and item > held { best = Some(item) }
  }
  best
}
fn List<T>.smallest<T: Ordered>() -> Option<T> {
  var best = self[0]
  for item in self {
    if best is Some(held) and item < held { best = Some(item) }
  }
  best
}
fn List<T>.grouped_by<K: Equal, E>(key: fn(T) -> K fails E) -> Map<K, List<T>> fails E {
  var places: Map<K, Int> = [:]
  var groups: List<List<T>> = []
  for item in self {
    const its = try key(item)
    if places[its] is Some(at) { groups[at] = (groups[at] else []).add(item) } else {
      places[its] = groups.count
      groups = groups.add([item])
    }
  }
  var made: Map<K, List<T>> = [:]
  for its, at in places { made[its] = groups[at] else [] }
  made
}
fn List<T>.without_repeats<T: Equal>() -> List<T> {
  var seen: Set<T> = empty_set()
  var made: List<T> = []
  for item in self {
    if not seen.contains(item) {
      seen = seen.add(item)
      made = made.add(item)
    }
  }
  made
}
fn List<T>.pieces(of: Int) -> List<List<T>> {
  if of < 1 { bug "Pieces hold at least 1 item." }
  var made: List<List<T>> = []
  var piece: List<T> = []
  for item in self {
    piece = piece.add(item)
    if piece.count == of {
      made = made.add(piece)
      piece = []
    }
  }
  if piece.is_empty() { made } else { made.add(piece) }
}
fn List<T>.paired<B>(with: List<B>) -> List<Pair<T, B>> {
  if self.count != with.count { bug "Lists that are paired have as many items as each other." }
  var made: List<Pair<T, B>> = []
  for at, left in self {
    if with[at] is Some(right) { made = made.add(Pair(left, right)) }
  }
  made
}
fn List<List<T>>.flat() -> List<T> {
  var made: List<T> = []
  for some in self { made = made.joined(some) }
  made
}
fn List<T>.map<R, E>(do: fn(T) -> R fails E) -> List<R> fails E {
  var made: List<R> = []
  for item in self { made = made.add(try do(item)) }
  made
}
fn List<T>.filter<E>(keep: fn(T) -> Bool fails E) -> List<T> fails E {
  var kept: List<T> = []
  for item in self {
    if try keep(item) { kept = kept.add(item) }
  }
  kept
}
fn List<T>.map_together<R, E>(do: fn(T) -> R fails E, limit: Int = 9223372036854775807) -> List<R> fails E native "map_together s"
fn List<T>.each_together<E>(do: fn(T) fails E, limit: Int = 9223372036854775807) fails E native "each_together s"
fn List<T>.change_each_together<E>(work: fn(T) -> T fails E) -> List<T> fails E native "change_each_together ob s"
fn List<T>.contains(item: T) -> Bool native "list_contains"
fn List<Text>.join(between: Text) -> Text native "list_join"
fn List<T>.sorted<T: Ordered>() -> List<T> { self.arranged(order_of(keys: self, largest_first: false, stable: false)) }
fn List<T>.sorted_by<K: Ordered, E>(key: fn(T) -> K fails E, largest_first: Bool = false, stable: Bool = true) -> List<T> fails E {
  const keys = try self.map(key)
  self.arranged(order_of(keys, largest_first, stable))
}
fn List<T>.sorted_by_each(by: List<Rank<T>>, stable: Bool = true) -> List<T> {
  var made = self
  var kept = stable
  for rank in by.reversed() {
    const order = rank.order
    made = made.arranged(order(items: made, stable: kept))
    kept = true
  }
  made
}
fn order_of<K: Ordered>(keys: List<K>, largest_first: Bool, stable: Bool) -> List<Int> {
  if stable { steady_order(keys, largest_first) } else { quick_order(keys, largest_first) }
}
fn steady_order<K: Ordered>(keys: List<K>, largest_first: Bool) -> List<Int> native "list_order"
fn quick_order<K: Ordered>(keys: List<K>, largest_first: Bool) -> List<Int> native "list_quick"
fn rank_by<T, K: Ordered>(key: fn(T) -> K, largest_first: Bool) -> Rank<T> {
  Rank(order: fn(items: List<T>, stable: Bool) { order_of(keys: items.map(key), largest_first, stable) })
}
fn List<T>.arranged(order: List<Int>) -> List<T> {
  var made: List<T> = []
  for at in order { made = made.add(self[at] else bug "An order holds only positions.") }
  made
}
fn List<T>.replace(at: Int, by: T) -> List<T> fails NoSuchItem {
  if at < 0 or at >= self.count { fail NoSuchItem(at) }
  var made = self
  made[at] = by
  made
}

fn Map<K, V>.count -> Int native "map_count"
fn Map<K, V>.is_empty() -> Bool { self.count == 0 }
fn Map<K, V>.contains(key: K) -> Bool native "map_contains"
fn Map<K, V>.remove(key: K) -> Map<K, V> native "map_remove ob"
fn Map<K, V>.keys() -> List<K> {
  var made: List<K> = []
  for key in self { made = made.add(key) }
  made
}
fn Map<K, V>.values() -> List<V> {
  var made: List<V> = []
  for _, value in self { made = made.add(value) }
  made
}
fn Map<K, V>.entries() -> List<Entry<K, V>> {
  var made: List<Entry<K, V>> = []
  for key, value in self { made = made.add(Entry(key: key, value: value)) }
  made
}

fn Map<K, V>.joined(other: Map<K, V>) -> Map<K, V> {
  var made = self
  for key, value in other { made[key] = value }
  made
}

fn make_set<T: Equal>(items: List<T>) -> Set<T> {
  var made: Set<T> = empty_set()
  for item in items { made = made.add(item) }
  made
}
fn empty_set<T: Equal>() -> Set<T> native "map_empty"
fn Set<T>.count -> Int native "map_count"
fn Set<T>.is_empty() -> Bool { self.count == 0 }
fn Set<T>.contains(item: T) -> Bool native "map_contains"
fn Set<T>.add(item: T) -> Set<T> native "map_add oo"
fn Set<T>.remove(item: T) -> Set<T> native "map_remove ob"
fn Set<T>.both(other: Set<T>) -> Set<T> {
  var made: Set<T> = empty_set()
  for item in self {
    if other.contains(item) { made = made.add(item) }
  }
  made
}
fn Set<T>.either(other: Set<T>) -> Set<T> {
  var made = self
  for item in other { made = made.add(item) }
  made
}
fn Set<T>.without(other: Set<T>) -> Set<T> {
  var made: Set<T> = empty_set()
  for item in self {
    if not other.contains(item) { made = made.add(item) }
  }
  made
}
