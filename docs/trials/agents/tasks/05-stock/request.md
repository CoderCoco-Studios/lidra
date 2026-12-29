Write `stock.lid`, a program for a small shop's storeroom that is used by typing
commands, one on each line, until the input ends:

- `receive <count> <item>` puts that many in the storeroom.
- `sell <count> <item>` takes that many out.

An item's name can have several words, and `Green Tea` and `green tea` are the same item,
shown in small letters. Counts are whole numbers from 1 up.

After each command it shows every item that has at least one left, in order of the
alphabet, one on each line, as `green tea: 5`. When nothing is left it shows
`Nothing in stock.`

There can never be fewer than none of an item. Selling more than there are changes
nothing and says `Only 5 of green tea.` (or `Only 0 of milk.`). Anything else that is typed
says `Type: receive <count> <item> or sell <count> <item>.`
