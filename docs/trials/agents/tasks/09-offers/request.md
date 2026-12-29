`cafe.lid` works out a bill: `lidra run cafe.lid "2 tea 2.35" "1 cake 4"` prints
`To pay: 8.70`.

The cafe now has offers. Put them in a file of their own, `offers.lid`, with its own goal,
and use them from `cafe.lid`:

- Of every three of the same item on one line, one is free: 3 teas cost as much as 2,
  and 7 teas as much as 5.
- After that, a bill of 50 or more gets 10% off.

When something was saved, the program prints a second line, `You saved: 2.35`, with
everything saved by both offers. When nothing was saved, there is no second line.

A person at the cafe asked that no offer ever makes the bill larger. Hold on to that.
