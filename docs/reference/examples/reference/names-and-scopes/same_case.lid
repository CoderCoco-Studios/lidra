module SameCase "Show a case that two types have."

type Light = Red | Green

type Wine = Red | White

fn stop(light: Light) -> Bool { light == Red }
test stop(Light.Red)

fn pick() -> Text {
  const chosen = Red
  if chosen is Red { "red" } else { "other" }
}
