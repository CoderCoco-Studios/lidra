// Every kind of value, there and back.
package main

import (
	"errors"
	"fmt"
	"math"
	"reflect"

	"wide"
)

func same(got, wanted any) {
	if !reflect.DeepEqual(got, wanted) {
		panic(fmt.Sprintf("got %#v, not %#v", got, wanted))
	}
}

func sure[T any](it T, err error) T {
	same(err, nil)
	return it
}

func panics(call func()) (why any) {
	defer func() { why = recover() }()
	call()
	panic("it did not panic")
}

func main() {
	ann := sure(wide.NewEmail("ann@x.org"))
	leaf := wide.Tree{Name: "leaf", Below: []wide.Tree{}}
	span := sure(wide.NewSpan(-1, 1))
	all := wide.All{
		Yes:        true,
		Whole:      math.MinInt64,
		Exact:      "-0.1234567890123456789012345678901234",
		Near:       1.0 / 3,
		Small:      wide.Small{A: -128, B: -32768, C: math.MinInt32, D: 255, E: 65535, F: math.MaxUint32, G: math.MaxUint64, H: 0.1},
		Words:      "\ufeffa\x00b 👍",
		Raw:        []byte{0, 255},
		Email:      ann,
		MaybeEmail: &ann,
		Color:      wide.ColorBlue,
		Shape:      wide.ShapeBoth{One: wide.ShapeCircle{At: wide.Point{X: 0.1, Y: math.Copysign(0, -1)}, Size: 1e300}, Default: wide.ShapeNowhere{}},
		Span:       &span,
		Tree:       wide.Tree{Name: "root", Below: []wide.Tree{leaf, leaf}, First: &leaf},
		Days:       []wide.Pair[string, int]{{Key: "2027-01-05", Value: 1}, {Key: "0001-01-01", Value: 2}},
		Colors:     []wide.Color{wide.ColorGreen, wide.ColorRed},
		ByColor:    []wide.Pair[wide.Color, []string]{{Key: wide.ColorRed, Value: []string{"", "x"}}},
		Maybe:      []*int{wide.Some(5), nil, wide.Some(0)},
		At:         "2027-01-05T09:30:00.5Z",
		Noon:       "09:30:00",
		Long:       "0.5",
		Weekday:    wide.Some(wide.WeekdayFriday),
		Page:       wide.PageEmail{Items: []wide.Email{ann}, Next: wide.Some(5)},
	}
	same(sure(wide.Same(all)), all)
	same(math.Signbit(sure(wide.Same(all)).Shape.(wide.ShapeBoth).One.(wide.ShapeCircle).At.Y), true)
	bare := all
	bare.MaybeEmail, bare.Span, bare.Weekday, bare.Near = nil, nil, nil, math.Inf(-1)
	same(sure(wide.Same(bare)), bare)
	bare.Near = math.NaN()
	same(math.IsNaN(sure(wide.Same(bare)).Near), true)

	_, err := wide.NewEmail("nobody")
	var noAt *wide.EmailHasAt
	same(errors.As(err, &noAt), true)
	same(err.Error(), "An address has an @ in it.")
	_, err = wide.Mail(wide.Email{Value: "nobody"})
	same(errors.As(err, &noAt), true)
	same(sure(wide.Mail(ann)), "ann@x.org")
	_, err = wide.NewSpan(2, 1)
	same(err.Error(), "A span ends after it starts.")
	bare.Span = &wide.Span{First: 2, Last: 1}
	_, err = wide.Same(bare)
	var order *wide.SpanInOrder
	same(errors.As(err, &order), true)

	// What Go allows and the library has no value for.
	bare.Span, bare.Shape = nil, nil
	same(panics(func() { wide.Same(bare) }), "what it was given is not a Shape: <nil>")
	bare.Shape, bare.Color = wide.ShapeNowhere{}, 3
	same(panics(func() { wide.Same(bare) }), "what it was given is not a Color: Color(3)")
	same(fmt.Sprint(wide.ColorGreen), "Green")

	same(wide.Start, wide.Span{First: 1, Last: 9})
	same(wide.Shapes, []wide.Shape{wide.ShapeNowhere{}, wide.ShapeCircle{At: wide.Point{X: 0.5, Y: -1}, Size: 2}, wide.ShapePath{Points: []wide.Point{}, Kind: wide.ColorBlue}, wide.ShapeBoth{One: wide.ShapeNowhere{}, Default: wide.ShapeNowhere{}}})
	same(wide.Ages, []wide.Pair[string, *int]{{Key: "Ann", Value: wide.Some(41)}, {Key: "Bo\"b"}})
	fmt.Println("all is well")
}
