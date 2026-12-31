package main

import (
	"errors"
	"fmt"

	"prices"
)

func main() {
	tea := prices.Line{Name: "Tea", Price: "2.50", Count: 3}
	milk := prices.Line{Name: "Milk", Price: "1000.50", Count: 1}

	sum, _ := prices.Total(prices.Order{Lines: []prices.Line{tea}, Code: prices.Some("TEN")})
	fmt.Println(sum)

	_, err := prices.Total(prices.Order{Lines: []prices.Line{tea}, Code: prices.Some("HALF")})
	var unknown *prices.NoSuchCode
	if errors.As(err, &unknown) {
		fmt.Println(unknown.Code, "|", err)
	}

	fmt.Println(prices.InCents(9, nil), prices.InCents(9, prices.Some(1000)))

	func() {
		defer func() { fmt.Println(recover()) }()
		prices.InCents(1<<62, nil)
	}()

	kept := prices.KeepThose([]prices.Line{tea, milk}, func(line prices.Line) bool { return line.Count > 1 })
	fmt.Println(kept)
}
