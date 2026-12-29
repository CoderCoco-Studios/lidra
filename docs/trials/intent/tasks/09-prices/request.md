`prices.lid` prints the price of a thing with a percentage off: `lidra run prices.lid lamp 10` prints
`lamp: 45.00`.

We are sending customers a coupon with an amount on it, which comes off after the percentage. Add it as a third
word:

    lidra run prices.lid lamp 10 5

prints `lamp: 40.00`. The third word can be left out, and a coupon that is not a number is refused as a bad
percentage is.
