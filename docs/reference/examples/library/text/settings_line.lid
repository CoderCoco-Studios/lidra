goal SettingsLine "Read one line of a settings file into its name and value."

module SettingsLine for SettingsLine

type Setting {
  name: Text
  value: Text
}

fn setting(line: Text) -> Option<Setting> {
  const name = line.before("=") else return None
  const value = line.after("=") else return None
  Some(Setting(name: name.trimmed().lowercase(), value: value.trimmed()))
}
test setting(" Color = dark blue ") == Some(Setting(
  name: "color",
  value: "dark blue",
))
test setting("no sign here") == None

fn main(terminal: Terminal) {
  const file = "Color = dark blue\nsize=12\n\nnot a setting\n"
  for line in file.lines() {
    if setting(line) is Some(found) {
      const name = found.name.padded_end(to: 8, with: ".")
      terminal.print("{name} {found.value}")
    }
  }
}
