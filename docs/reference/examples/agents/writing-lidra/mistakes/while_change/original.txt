goal Shop "Sell tea."

module Shop for Shop

fn shout(names: List<Text>) -> List<Text> {
  for name in names { name = name.uppercase() }
  names
}
