// The part of a bridge to Go packages that is the same for all of them: it takes a
// message apart, calls what it is for, and writes the answer. Values that stay in a
// package are kept in a table, and the program knows them by their place there.
package main

import (
	"bytes"
	"context"
	"encoding/base64"
	"encoding/binary"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"math"
	"reflect"
	"runtime"
	"sort"
	"strconv"
	"strings"
	"sync"
	"time"
	"unicode/utf8"
)

// way is one thing that a program can ask of a package.
type way struct {
	what kind
	// The function, or where the variable is, or the constant.
	it any
	// The type whose field this is, or that is made.
	of     reflect.Type
	fields []string
	// The last result says whether there is one.
	ok bool
	// Nothing may come back, and is told as such.
	maybe bool
	// What the function takes any number of cannot come, so it gets none.
	short bool
	// What a writer among the inputs was given is the result.
	out bool
	// Names an error of the package.
	named func(error) string
	name  string
	// What the shape promises, where nil can come instead.
	gives string
	// Which input is the result as the function leaves it, counted from 1.
	back int
}

type kind int

const (
	function kind = iota
	constant
	variable
	getter
	setter
	maker
)

type fault struct{ name, code, said string }

// failed is an error that a function gave, and not one that it panicked with.
type failed struct{ err error }

// ---- What is kept ----

var kept = struct {
	sync.Mutex
	all  map[int64]any
	next int64
}{all: map[int64]any{}, next: 1}

func keep(it any) int64 {
	kept.Lock()
	defer kept.Unlock()
	place := kept.next
	kept.next++
	kept.all[place] = it
	return place
}

func at(place int64) any {
	kept.Lock()
	defer kept.Unlock()
	it, there := kept.all[place]
	if !there {
		panic(fault{"Gone", "", "the library no longer has what it was given"})
	}
	return it
}

func release(place int64) {
	kept.Lock()
	defer kept.Unlock()
	delete(kept.all, place)
}

// ---- Types that are looked at in a way of their own ----

var (
	timeType    = reflect.TypeFor[time.Time]()
	lengthType  = reflect.TypeFor[time.Duration]()
	errorType   = reflect.TypeFor[error]()
	contextType = reflect.TypeFor[context.Context]()
	writerType  = reflect.TypeFor[io.Writer]()
	anyType     = reflect.TypeFor[any]()
	streams     = map[reflect.Type]bool{
		reflect.TypeFor[io.Reader](): true, reflect.TypeFor[io.ReadCloser](): true, reflect.TypeFor[io.ReadSeeker](): true,
		reflect.TypeFor[io.ReadSeekCloser](): true, reflect.TypeFor[io.ReaderAt](): true, reflect.TypeFor[io.ByteReader](): true,
		reflect.TypeFor[io.ByteScanner](): true, reflect.TypeFor[io.RuneReader](): true, reflect.TypeFor[io.RuneScanner](): true,
	}
)

// closed is a value of the program that Go only carries, by its place there, which is the
// same for equal ones. The place 0 is Go's empty value, and no value of the program.
// @spec GO-019
type closed struct{ place int64 }

// small is a number of 8 bits in a generic function, where a list of them is no bytes.
type small uint8

var closedType, smallType = reflect.TypeFor[closed](), reflect.TypeFor[small]()

func isByte(t reflect.Type) bool { return t.Kind() == reflect.Uint8 && t != smallType }

// stream is bytes that were given where a package reads.
type stream struct{ *bytes.Reader }

func (stream) Close() error { return nil }

// isAny says whether a type can hold what no type says, which crosses as JSON.
func isAny(t reflect.Type) bool {
	switch t.Kind() {
	case reflect.Interface:
		return t.NumMethod() == 0
	case reflect.Slice, reflect.Array:
		return isAny(t.Elem())
	case reflect.Map:
		return isAny(t.Elem())
	}
	return false
}

// isPlain says whether a pointer to this type only says that there may be nothing.
func isPlain(t reflect.Type) bool {
	switch t.Kind() {
	case reflect.Struct:
		return t == timeType || t == closedType
	case reflect.Interface, reflect.Pointer, reflect.Func, reflect.Chan:
		return false
	}
	return true
}

// ---- Taking a message apart ----

type call struct {
	in  []byte
	out []byte
	// What a writer among the inputs is given.
	written *bytes.Buffer
}

func (c *call) number() int64 {
	it := int64(binary.LittleEndian.Uint64(c.in))
	c.in = c.in[8:]
	return it
}

func (c *call) bytes() []byte {
	size := c.number()
	it := append([]byte{}, c.in[:size]...)
	c.in = c.in[(size+7)&^7+8:]
	return it
}

func (c *call) take(t reflect.Type) reflect.Value {
	made := reflect.New(t).Elem()
	switch {
	case t == timeType:
		made.Set(reflect.ValueOf(time.Unix(0, c.number()).UTC()))
		return made
	case t == closedType:
		made.Set(reflect.ValueOf(closed{c.number()}))
		return made
	case t == contextType:
		made.Set(reflect.ValueOf(context.Background()))
		return made
	case t == errorType:
		if c.number() != 0 {
			made.Set(reflect.ValueOf(errors.New(string(c.bytes()))))
		}
		return made
	case t == writerType:
		c.written = &bytes.Buffer{}
		made.Set(reflect.ValueOf(c.written))
		return made
	case streams[t]:
		made.Set(reflect.ValueOf(stream{bytes.NewReader(c.bytes())}))
		return made
	case isAny(t):
		reader := json.NewDecoder(bytes.NewReader(c.bytes()))
		reader.UseNumber()
		var tree any
		if err := reader.Decode(&tree); err != nil {
			panic(fault{"NotJSON", "", err.Error()})
		}
		fill(made, tree)
		return made
	}
	switch t.Kind() {
	case reflect.Bool:
		made.SetBool(c.number() != 0)
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		number := c.number()
		if made.OverflowInt(number) {
			panic(fault{"TooBig", "", fmt.Sprintf("%d does not fit in %s", number, t)})
		}
		made.SetInt(number)
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64, reflect.Uintptr:
		number := uint64(c.number())
		if made.OverflowUint(number) {
			panic(fault{"TooBig", "", fmt.Sprintf("%d does not fit in %s", number, t)})
		}
		made.SetUint(number)
	case reflect.Float32, reflect.Float64:
		made.SetFloat(math.Float64frombits(uint64(c.number())))
	case reflect.String:
		made.SetString(string(c.bytes()))
	case reflect.Slice:
		if isByte(t.Elem()) {
			made.SetBytes(c.bytes())
			break
		}
		for range c.number() {
			made = reflect.Append(made, c.take(t.Elem()))
		}
	case reflect.Array:
		if isByte(t.Elem()) {
			given := c.bytes()
			fits(len(given), t)
			reflect.Copy(made, reflect.ValueOf(given))
			break
		}
		count := int(c.number())
		fits(count, t)
		for i := range count {
			made.Index(i).Set(c.take(t.Elem()))
		}
	case reflect.Map:
		made.Set(reflect.MakeMap(t))
		for range c.number() {
			key, value := c.take(t.Key()), reflect.Zero(t.Elem())
			if !isEmpty(t.Elem()) {
				value = c.take(t.Elem())
			}
			made.SetMapIndex(key, value)
		}
	case reflect.Pointer:
		of := t.Elem()
		if isPlain(of) || of.Kind() == reflect.Struct && records[of] {
			if isPlain(of) && c.number() == 0 {
				break
			}
			made.Set(reflect.New(of))
			made.Elem().Set(c.take(of))
			break
		}
		made.Set(reflect.ValueOf(at(c.number())))
	case reflect.Struct:
		if !records[t] {
			made.Set(reflect.ValueOf(at(c.number())).Elem())
			break
		}
		for i := range t.NumField() {
			made.Field(i).Set(c.take(t.Field(i).Type))
		}
	case reflect.Func:
		if t.PkgPath() == "iter" {
			made.Set(c.sequence(t))
			break
		}
		//glue: if !stays[t] {
		//glue: 	made.Set(lend(c, t))
		//glue: 	break
		//glue: }
		made.Set(reflect.ValueOf(at(c.number())))
	default:
		made.Set(reflect.ValueOf(at(c.number())))
	}
	return made
}

// sequence takes a list or a map, and gives it as what goes through its items.
// @spec GO-021
func (c *call) sequence(t reflect.Type) reflect.Value {
	yield := t.In(0)
	all := make([][]reflect.Value, c.number())
	for i := range all {
		for at := range yield.NumIn() {
			all[i] = append(all[i], c.take(yield.In(at)))
		}
	}
	return reflect.MakeFunc(t, func(given []reflect.Value) []reflect.Value {
		for _, one := range all {
			if !given[0].Call(one)[0].Bool() {
				break
			}
		}
		return nil
	})
}

func fits(count int, t reflect.Type) {
	if count != t.Len() {
		panic(fault{"WrongSize", "", fmt.Sprintf("it takes %d, and was given %d", t.Len(), count)})
	}
}

func isEmpty(t reflect.Type) bool { return t.Kind() == reflect.Struct && t.NumField() == 0 }

// ---- Writing an answer ----

func (c *call) put(number int64) { c.out = binary.LittleEndian.AppendUint64(c.out, uint64(number)) }

func (c *call) putBytes(it []byte) {
	c.put(int64(len(it)))
	c.out = append(c.out, it...)
	for len(c.out)%8 != 0 {
		c.out = append(c.out, 0)
	}
}

// isNil says whether there is nothing where the shape promises something.
func isNil(it reflect.Value) bool {
	switch it.Kind() {
	case reflect.Interface, reflect.Pointer, reflect.Func:
		return it.IsNil()
	}
	return it.Type() == closedType && it.IsZero()
}

func (c *call) give(it reflect.Value) {
	t := it.Type()
	switch {
	case t == timeType:
		moment := it.Interface().(time.Time)
		if moment.Year() < 1678 || moment.Year() > 2261 {
			// A time that was never set is one, and is the oldest that crosses.
			c.put(math.MinInt64)
			return
		}
		c.put(moment.UnixNano())
		return
	case t == closedType:
		if it.IsZero() {
			// @spec GO-020
			panic(fault{"Nil", "", "Go's empty value"})
		}
		c.put(it.Interface().(closed).place)
		return
	case t == errorType:
		if it.IsNil() {
			c.put(0)
			return
		}
		c.put(1)
		c.putBytes([]byte(it.Interface().(error).Error()))
		return
	case streams[t]:
		if it.IsNil() {
			c.putBytes(nil)
			return
		}
		whole, err := io.ReadAll(it.Interface().(io.Reader))
		if closer, can := it.Interface().(io.Closer); can {
			closer.Close()
		}
		if err != nil {
			panic(failed{err})
		}
		c.putBytes(whole)
		return
	case isAny(t):
		c.putBytes([]byte(said(it)))
		return
	}
	switch t.Kind() {
	case reflect.Bool:
		if it.Bool() {
			c.put(1)
		} else {
			c.put(0)
		}
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		c.put(it.Int())
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64, reflect.Uintptr:
		c.put(int64(it.Uint()))
	case reflect.Float32, reflect.Float64:
		c.put(int64(math.Float64bits(it.Float())))
	case reflect.String:
		c.putBytes([]byte(whole(it.String())))
	case reflect.Slice, reflect.Array:
		if isByte(t.Elem()) {
			whole := make([]byte, it.Len())
			reflect.Copy(reflect.ValueOf(whole), it)
			c.putBytes(whole)
			break
		}
		c.put(int64(it.Len()))
		for i := range it.Len() {
			c.give(it.Index(i))
		}
	case reflect.Map:
		c.put(int64(it.Len()))
		for _, key := range inOrder(it) {
			c.give(key)
			if !isEmpty(t.Elem()) {
				c.give(it.MapIndex(key))
			}
		}
	case reflect.Pointer:
		of := t.Elem()
		if isPlain(of) {
			if it.IsNil() {
				c.put(0)
				break
			}
			c.put(1)
			c.give(it.Elem())
			break
		}
		some(it)
		if of.Kind() == reflect.Struct && records[of] {
			c.give(it.Elem())
			break
		}
		c.put(keep(it.Interface()))
	case reflect.Struct:
		if records[t] {
			for i := range t.NumField() {
				c.give(it.Field(i))
			}
			break
		}
		own := reflect.New(t)
		own.Elem().Set(it)
		c.put(keep(own.Interface()))
	case reflect.Func:
		some(it)
		if count, each := items(t); each {
			var all [][]reflect.Value
			count(it, func(one []reflect.Value) { all = append(all, one) })
			c.put(int64(len(all)))
			for _, one := range all {
				for _, part := range one {
					c.give(part)
				}
			}
			break
		}
		c.put(keep(it.Interface()))
	default:
		some(it)
		c.put(keep(it.Interface()))
	}
}

// whole gives a text back if it is one: Go keeps any bytes in a string.
// @spec TYPE-044
func whole(text string) string {
	if !utf8.ValidString(text) {
		panic(fault{"NotText", "", "it gave bytes that are not a text"})
	}
	return text
}

func some(it reflect.Value) {
	if isNil(it) {
		panic(fault{"Nil", "", "nil"})
	}
}

// items gives what goes through an iter.Seq, or the pairs that go through an iter.Seq2.
func items(t reflect.Type) (func(reflect.Value, func([]reflect.Value)), bool) {
	if t.PkgPath() != "iter" {
		return nil, false
	}
	return func(it reflect.Value, each func([]reflect.Value)) {
		yield := reflect.MakeFunc(t.In(0), func(given []reflect.Value) []reflect.Value {
			each(given)
			return []reflect.Value{reflect.ValueOf(true)}
		})
		it.Call([]reflect.Value{yield})
	}, true
}

// inOrder gives the keys of a map, always in the same order.
func inOrder(of reflect.Value) []reflect.Value {
	keys := of.MapKeys()
	sort.SliceStable(keys, func(i, j int) bool {
		a, b := keys[i], keys[j]
		switch {
		case a.CanInt():
			return a.Int() < b.Int()
		case a.CanUint():
			return a.Uint() < b.Uint()
		case a.CanFloat():
			return a.Float() < b.Float()
		case a.Kind() == reflect.String:
			return a.String() < b.String()
		case a.Type() == closedType:
			return a.Interface().(closed).place < b.Interface().(closed).place
		}
		return false
	})
	return keys
}

// ---- What no type says, as JSON ----

func fill(to reflect.Value, tree any) {
	t := to.Type()
	if held, is := tree.(map[string]any); is && len(held) == 1 {
		if _, is := held["$none"]; is {
			return
		}
		if text, is := held["$bytes"].(string); is {
			whole, _ := base64.StdEncoding.DecodeString(text)
			set(to, reflect.ValueOf(whole))
			return
		}
		if text, is := held["$time"].(string); is {
			moment, _ := time.Parse(time.RFC3339Nano, text)
			set(to, reflect.ValueOf(moment))
			return
		}
		if text, is := held["$float"].(string); is {
			number, _ := strconv.ParseFloat(text, 64)
			set(to, reflect.ValueOf(number))
			return
		}
	}
	switch it := tree.(type) {
	case nil:
	case json.Number:
		if whole, err := it.Int64(); err == nil {
			set(to, reflect.ValueOf(int(whole)))
		} else if number, err := it.Float64(); err == nil {
			set(to, reflect.ValueOf(number))
		}
	case []any:
		if t.Kind() == reflect.Array {
			fits(len(it), t)
			for i, one := range it {
				fill(to.Index(i), one)
			}
			return
		}
		made := reflect.ValueOf(make([]any, len(it)))
		if t.Kind() == reflect.Slice {
			made = reflect.MakeSlice(t, len(it), len(it))
		}
		for i, one := range it {
			fill(made.Index(i), one)
		}
		to.Set(made)
	case map[string]any:
		made := reflect.ValueOf(map[string]any{})
		if t.Kind() == reflect.Map {
			made = reflect.MakeMap(t)
		}
		for name, one := range it {
			key, value := reflect.New(made.Type().Key()).Elem(), reflect.New(made.Type().Elem()).Elem()
			if key.Kind() == reflect.String {
				key.SetString(name)
			} else {
				fill(key, json.Number(name))
			}
			fill(value, one)
			made.SetMapIndex(key, value)
		}
		to.Set(made)
	default:
		set(to, reflect.ValueOf(tree))
	}
}

func set(to, it reflect.Value) {
	if !it.CanConvert(to.Type()) {
		panic(fault{"WrongKind", "", fmt.Sprintf("it takes %s, and was given %s", to.Type(), it.Type())})
	}
	to.Set(it.Convert(to.Type()))
}

// said writes any value as JSON, with marks for what JSON lacks.
func said(it reflect.Value) string {
	if !it.IsValid() {
		return "null"
	}
	text := func(of string) string {
		var made bytes.Buffer
		writer := json.NewEncoder(&made)
		writer.SetEscapeHTML(false)
		writer.Encode(of)
		return strings.TrimSuffix(made.String(), "\n")
	}
	if it.Type() == timeType {
		return `{"$time":` + text(it.Interface().(time.Time).UTC().Format("2006-01-02T15:04:05.000Z")) + `}`
	}
	switch it.Kind() {
	case reflect.Interface, reflect.Pointer:
		if it.IsNil() {
			return "null"
		}
		if err, is := it.Interface().(error); is {
			return text(err.Error())
		}
		return said(it.Elem())
	case reflect.Bool:
		return strconv.FormatBool(it.Bool())
	case reflect.String:
		return text(whole(it.String()))
	case reflect.Float32, reflect.Float64:
		number := it.Float()
		switch {
		case math.IsNaN(number):
			return `{"$float":"NaN"}`
		case math.IsInf(number, 1):
			return `{"$float":"Infinity"}`
		case math.IsInf(number, -1):
			return `{"$float":"-Infinity"}`
		}
		return strconv.FormatFloat(number, 'g', -1, 64)
	case reflect.Slice, reflect.Array:
		if isByte(it.Type().Elem()) {
			whole := make([]byte, it.Len())
			reflect.Copy(reflect.ValueOf(whole), it)
			return `{"$bytes":` + text(base64.StdEncoding.EncodeToString(whole)) + `}`
		}
		parts := make([]string, it.Len())
		for i := range parts {
			parts[i] = said(it.Index(i))
		}
		return "[" + strings.Join(parts, ",") + "]"
	case reflect.Map:
		var parts []string
		for _, key := range inOrder(it) {
			parts = append(parts, text(fmt.Sprint(key.Interface()))+":"+said(it.MapIndex(key)))
		}
		return "{" + strings.Join(parts, ",") + "}"
	case reflect.Struct:
		var parts []string
		for i := range it.NumField() {
			if field := it.Type().Field(i); field.IsExported() {
				parts = append(parts, text(field.Name)+":"+said(it.Field(i)))
			}
		}
		return "{" + strings.Join(parts, ",") + "}"
	case reflect.Func, reflect.Chan, reflect.UnsafePointer, reflect.Complex64, reflect.Complex128:
		return text(it.Type().String())
	}
	return fmt.Sprint(it.Interface())
}

// ---- Calling ----

func (c *call) does(w way) {
	var results []reflect.Value
	switch w.what {
	case constant:
		results = []reflect.Value{reflect.ValueOf(w.it)}
	case variable:
		results = []reflect.Value{reflect.ValueOf(w.it).Elem()}
	case getter:
		results = []reflect.Value{reflect.ValueOf(at(c.number())).Elem().FieldByName(w.fields[0])}
	case setter:
		field := reflect.ValueOf(at(c.number())).Elem().FieldByName(w.fields[0])
		field.Set(c.take(field.Type()))
	case maker:
		made := reflect.New(w.of)
		for _, name := range w.fields {
			field := made.Elem().FieldByName(name)
			// Where there may be nothing already, that says it.
			if maybe := field.Type(); maybe == errorType || maybe.Kind() == reflect.Pointer && isPlain(maybe.Elem()) || c.number() != 0 {
				field.Set(c.take(maybe))
			}
		}
		results = []reflect.Value{made}
	case function:
		it := reflect.ValueOf(w.it)
		t := it.Type()
		given := make([]reflect.Value, t.NumIn())
		for i := range given {
			if w.short && i == len(given)-1 {
				given[i] = reflect.Zero(t.In(i))
				break
			}
			given[i] = c.take(t.In(i))
		}
		if t.IsVariadic() {
			results = it.CallSlice(given)
		} else {
			results = it.Call(given)
		}
		if last := len(results) - 1; last >= 0 && t.Out(last) == errorType {
			if err := results[last]; !err.IsNil() {
				panic(failed{err.Interface().(error)})
			}
			results = results[:last]
		}
		if w.back > 0 {
			results = given[w.back-1 : w.back]
		}
		runtime.KeepAlive(given)
	}
	if w.out {
		c.putBytes(c.written.Bytes())
		return
	}
	if w.ok {
		if !results[1].Bool() {
			c.put(0)
			return
		}
		c.put(1)
		results = results[:1]
	} else if w.maybe {
		if isNil(results[0]) {
			c.put(0)
			return
		}
		c.put(1)
	}
	for _, result := range results {
		c.give(result)
	}
}

// faultOf tells of an error by the package's own name for it, and by its type.
func faultOf(err error, named func(error) string) fault {
	name := ""
	if named != nil {
		name = named(err)
	}
	for _, one := range []struct {
		err  error
		name string
	}{{io.EOF, "EOF"}, {io.ErrUnexpectedEOF, "ErrUnexpectedEOF"}, {fs.ErrNotExist, "ErrNotExist"}, {fs.ErrExist, "ErrExist"}, {fs.ErrPermission, "ErrPermission"}, {context.DeadlineExceeded, "DeadlineExceeded"}, {context.Canceled, "Canceled"}} {
		if name == "" && errors.Is(err, one.err) {
			name = one.name
		}
	}
	code := ""
	for at := err; at != nil && code == ""; at = errors.Unwrap(at) {
		t := reflect.TypeOf(at)
		if t.Kind() == reflect.Pointer {
			t = t.Elem()
		}
		if t.Name() != "" && t.Name()[0] >= 'A' && t.Name()[0] <= 'Z' {
			code = t.Name()
		}
	}
	if name == "" {
		name, code = code, ""
	}
	return fault{name, code, err.Error()}
}

func answer(message []byte) (out []byte) {
	c := &call{in: message, out: make([]byte, 8)}
	var w way
	defer func() {
		why := recover()
		if why == nil {
			return
		}
		//glue: if stops := stoppedBy(why); stops != nil {
		//glue: 	out = stops.answer()
		//glue: 	return
		//glue: }
		var told fault
		switch why := why.(type) {
		case fault:
			told = why
			if told.name == "Nil" {
				told.said = w.name + " gave " + why.said
				if w.gives != "" {
					told.said += ". If it may, write -> Option<" + w.gives + "> in its typings, with own"
				}
			}
		case failed:
			told = faultOf(why.err, w.named)
		default:
			told = fault{"Panic", "", fmt.Sprint(why)}
		}
		c = &call{}
		c.put(1)
		c.putBytes([]byte(told.name))
		c.putBytes([]byte(told.code))
		c.putBytes([]byte(strings.ToValidUTF8(told.said, "\uFFFD")))
		out = c.out
	}()
	which := c.number()
	if which == 0 {
		release(c.number())
		return c.out
	}
	w = find(which)
	if w.it == nil && w.of == nil {
		panic(fault{"Missing", "", "it is not in this bridge"})
	}
	c.does(w)
	return c.out
}

func main() {}
