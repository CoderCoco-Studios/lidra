module Shop "Sell tea."

fn shout(names: List<Text>) -> List<Text> {
  for name in names { name = name.uppercase() }
  names
}
