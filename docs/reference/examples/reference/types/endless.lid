module Endless "Show a type that would never end."

type Folder {
  name: Text
  parent: Folder
}
