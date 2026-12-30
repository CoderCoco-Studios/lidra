goal Counter "Count visitors at the door."
  rule not_below_zero "The count never goes below zero."

app Counter for Counter
  state count: Int = 0
    choice from_zero "Starts empty each morning. Yesterday's count lost: nobody asked for it."

error AtZero "It is already zero."

action more()
  goal "One visitor came in."
{
  count += 1
}

action less() fails AtZero
  keeps not_below_zero
{
  if count == 0 { fail AtZero }
  count -= 1
}
test not_below_zero: after [more(), less()] count == 0
