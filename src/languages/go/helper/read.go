// Reads what Go packages offer with Go's own type checker, says it in a form that
// Lidra reads, and writes the table of a bridge that calls all of it.
//
// It is run in a folder with these files: asked, whose lines are "words" and "known" with
// the names that Lidra has itself, and "package" with an import path, and the file that its
// offer goes to; and exports, with where each package's types are.
package main

import (
	"bufio"
	"fmt"
	"go/constant"
	"go/importer"
	"go/token"
	"go/types"
	"hash/fnv"
	"io"
	"os"
	"sort"
	"strconv"
	"strings"
	"unicode"
)

var words, known = map[string]bool{}, map[string]bool{}

func must[T any](it T, err error) T {
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
	return it
}

func lines(name string) []string {
	return strings.Split(strings.TrimSpace(string(must(os.ReadFile(name)))), "\n")
}

func main() {
	exports := map[string]string{}
	for _, line := range lines("exports") {
		path, file, _ := strings.Cut(line, "\t")
		exports[path] = file
	}
	from := importer.ForCompiler(token.NewFileSet(), "gc", func(path string) (io.ReadCloser, error) {
		file, there := exports[path]
		if !there || file == "" {
			return nil, fmt.Errorf("there is no package %s", path)
		}
		return os.Open(file)
	})
	table := &table{aliases: map[string]string{}, records: map[string]bool{}, stays: map[string]bool{}}
	for _, line := range lines("asked") {
		if parts := strings.Split(line, "\t"); parts[0] == "package" {
			asked[parts[1]] = parts[2]
		}
	}
	for _, line := range lines("asked") {
		parts := strings.Split(line, "\t")
		switch parts[0] {
		case "words":
			for _, word := range parts[1:] {
				words[word] = true
			}
		case "known":
			for _, word := range parts[1:] {
				known[word] = true
			}
		case "package":
			read(must(from.Import(parts[1])), parts[2], parts[3], table)
		}
	}
	table.write("table.go")
}

// The packages that the program imports, by their paths, with the names it has for them.
var asked = map[string]string{}

func shown(path string) string {
	if name := asked[path]; name != "" {
		return name
	}
	return path
}

// ---- The table of the bridge ----

type table struct {
	// What only a program that gives a package a function needs, as lines.
	glue    []string
	late    bool
	aliases map[string]string
	records map[string]bool
	// The types of functions that stay in their package.
	stays map[string]bool
	ways  []string
	named []string
}

// of gives the name that a package has in the bridge.
func (t *table) of(path string) string {
	if t.aliases[path] == "" {
		t.aliases[path] = fmt.Sprintf("p%d", len(t.aliases))
	}
	return t.aliases[path]
}

func (t *table) write(name string) {
	file := must(os.Create(name))
	out := bufio.NewWriter(file)
	fmt.Fprint(out, "package main\n\nimport (\n\t\"errors\"\n\t\"io\"\n\t\"reflect\"\n")
	paths := []string{}
	all := strings.Join(t.named, "") + strings.Join(t.ways, "")
	for one := range t.records {
		all += one
	}
	for one := range t.stays {
		all += one
	}
	for path, alias := range t.aliases {
		if strings.Contains(all, alias+".") {
			paths = append(paths, path)
		}
	}
	sort.Strings(paths)
	for _, path := range paths {
		fmt.Fprintf(out, "\t%s %q\n", t.aliases[path], path)
	}
	fmt.Fprint(out, ")\n\nvar _, _, _ = errors.Is, io.ReadAll, reflect.ValueOf\n\nvar records = map[reflect.Type]bool{\n")
	list := func(of map[string]bool) {
		all := []string{}
		for one := range of {
			all = append(all, one)
		}
		sort.Strings(all)
		for _, one := range all {
			fmt.Fprintf(out, "\treflect.TypeFor[%s](): true,\n", one)
		}
		fmt.Fprint(out, "}\n\n")
	}
	list(t.records)
	fmt.Fprint(out, "// Functions of these types stay in their package.\nvar stays = map[reflect.Type]bool{\n")
	list(t.stays)
	for _, one := range t.named {
		fmt.Fprint(out, one)
	}
	fmt.Fprint(out, "func find(which int64) way {\n\tswitch which {\n")
	for _, one := range t.ways {
		fmt.Fprint(out, one)
	}
	fmt.Fprint(out, "\t}\n\treturn way{}\n}\n")
	must(0, out.Flush())
	must(0, file.Close())
	glue := ""
	for path, alias := range t.aliases {
		paths = append(paths, fmt.Sprintf("alias\t%s\t%s\n", alias, path))
	}
	paths = paths[len(paths)-len(t.aliases):]
	sort.Strings(paths)
	glue = strings.Join(paths, "") + strings.Join(t.glue, "")
	must(0, os.WriteFile("glue", []byte(glue), 0o644))
}

// number is which function a message is for. Lidra works it out the same way.
func number(key string) int64 {
	hash := fnv.New128a()
	hash.Write([]byte(key))
	whole := must(strconv.ParseInt(fmt.Sprintf("%x", hash.Sum(nil))[:15], 16, 64))
	return whole + 1
}

// ---- Names ----

// snake writes a name of Go's as Lidra does: ParseURL is parse_url.
func snake(name string) string {
	letters := []rune(name)
	var made strings.Builder
	lower := func(at int) bool { return at < len(letters) && unicode.IsLower(letters[at]) }
	upper := func(at int) bool { return at >= 0 && at < len(letters) && unicode.IsUpper(letters[at]) }
	for i, letter := range letters {
		if letter == '_' {
			if made.Len() > 0 && i+1 < len(letters) {
				made.WriteRune('_')
			}
			continue
		}
		if upper(i) && i > 0 && letters[i-1] != '_' {
			// The last capital of several begins a word, as in HTTPServer, unless what
			// follows is only the s of URLs or the v of IPv4.
			ends := i+1 < len(letters) && letters[i+1] == 's' && !lower(i+2) || i+2 < len(letters) && letters[i+1] == 'v' && unicode.IsDigit(letters[i+2])
			if !upper(i-1) || lower(i+1) && !ends {
				made.WriteRune('_')
			}
		}
		made.WriteRune(unicode.ToLower(letter))
	}
	own := strings.Trim(made.String(), "_")
	if own == "" || unicode.IsDigit([]rune(own)[0]) {
		own = "value" + own
	}
	if words[own] || own == "self" {
		own += "_"
	}
	return own
}

func camel(name string) string {
	made := ""
	for _, part := range strings.FieldsFunc(name, func(letter rune) bool { return !unicode.IsLetter(letter) && !unicode.IsDigit(letter) }) {
		made += strings.ToUpper(part[:1]) + part[1:]
	}
	return made
}

func isKnown(name string) bool {
	number := strings.TrimRight(name, "0123456789")
	return known[name] || number == "Int" || number == "UInt" || number == "Float"
}

// ---- Reading a package ----

type reader struct {
	pack  *types.Package
	path  string
	table *table
	out   *bufio.Writer
	// What each type is called in the bridge, and in Lidra.
	exprs map[*types.TypeName]string
	names map[*types.TypeName]string
	taken map[string]bool
	order []*types.TypeName
	// Whether a type of another package may still be added.
	open bool
	// Names of functions, by what they are on.
	has map[string]bool
	// Whether each type is a record, while and after that is worked out.
	record map[*types.TypeName]bool
	groups map[string]bool
	errors string
	// What takes a function, which waits until all else is read.
	later []func()
	// The named types of functions that some function gives, such as options.
	makes map[*types.TypeName]bool
	// The type parameters of the function that is read now.
	opened map[*types.TypeParam]opened
	opens  []opened
}

// opened is a type parameter of a function.
type opened struct {
	// Its name in the shape, unless it is made of others.
	name string
	// What it is made of, such as the list of a function for any type of list.
	made types.Type
	// How the bridge names its type, where $0 stands for what the first name is.
	code string
	// The types it can be, by Lidra's names for them, and whether Go compares its values.
	can     []string
	compare bool
}

// refusal is why something cannot cross, to follow "it takes" or "it gives".
type refusal string

const generic = "it is a generic type"

// choices are the types that a type parameter is tried with. What is closed and what is
// small have types of their own in the bridge.
var choices = func() []struct {
	name string
	it   types.Type
} {
	named := func(name string, under types.Type) types.Type {
		return types.NewNamed(types.NewTypeName(token.NoPos, nil, name, nil), under, nil)
	}
	place := types.NewField(token.NoPos, nil, "place", types.Typ[types.Int64], false)
	return []struct {
		name string
		it   types.Type
	}{
		{"closed", named("closed", types.NewStruct([]*types.Var{place}, nil))},
		{"Bool", types.Typ[types.Bool]}, {"Int", types.Typ[types.Int]}, {"Int8", types.Typ[types.Int8]}, {"Int16", types.Typ[types.Int16]}, {"Int32", types.Typ[types.Int32]},
		{"UInt8", named("small", types.Typ[types.Uint8])}, {"UInt16", types.Typ[types.Uint16]}, {"UInt32", types.Typ[types.Uint32]}, {"UInt64", types.Typ[types.Uint64]},
		{"Float", types.Typ[types.Float64]}, {"Float32", types.Typ[types.Float32]}, {"Text", types.Typ[types.String]},
	}
}()

// openAll gives the type parameters of a function names, or says why it cannot be called.
// @spec GO-017
func (r *reader) openAll(all *types.TypeParamList) refusal {
	r.opened, r.opens = map[*types.TypeParam]opened{}, nil
	var made []*types.TypeParam
	names := map[string]bool{}
	count := 0
	for i := range all.Len() {
		it := all.At(i)
		under := it.Constraint().Underlying().(*types.Interface)
		if under.NumMethods() > 0 {
			return "a type with functions of its own"
		}
		if of := onlyOne(under); of != nil {
			switch of.Underlying().(type) {
			case *types.Slice, *types.Map:
				r.opened[it] = opened{made: of}
				made = append(made, it)
				continue
			}
		}
		one := opened{name: camel(it.Obj().Name()), code: "$" + strconv.Itoa(count), compare: under.IsComparable()}
		for names[one.name] || isKnown(one.name) || r.taken[one.name] {
			one.name += "Kind"
		}
		names[one.name] = true
		count++
		for _, choice := range choices {
			if types.Satisfies(choice.it, under) {
				one.can = append(one.can, choice.name)
			}
		}
		if len(one.can) == 0 {
			return refusal("a type that is " + r.shown(it.Constraint()))
		}
		r.opened[it] = one
		r.opens = append(r.opens, one)
	}
	for _, it := range made {
		one := r.opened[it]
		one.code = r.coded(one.made)
		r.opened[it] = one
	}
	return ""
}

// onlyOne gives the one type whose kind a constraint asks for, if it asks for one.
func onlyOne(of *types.Interface) types.Type {
	if of.NumEmbeddeds() != 1 {
		return nil
	}
	switch it := of.EmbeddedType(0).(type) {
	case *types.Union:
		if it.Len() == 1 {
			return it.Term(0).Type()
		}
	default:
		if under, is := it.Underlying().(*types.Interface); is {
			return onlyOne(under)
		}
		return it
	}
	return nil
}

// coded writes a type that type parameters are in, as the bridge names it.
func (r *reader) coded(t types.Type) string {
	switch it := types.Unalias(t).(type) {
	case *types.TypeParam:
		if one := r.opened[it]; one.made == nil {
			return one.code
		}
		return r.coded(r.opened[it].made)
	case *types.Slice:
		return "[]" + r.coded(it.Elem())
	case *types.Map:
		return "map[" + r.coded(it.Key()) + "]" + r.coded(it.Elem())
	}
	return types.TypeString(t, func(of *types.Package) string { return r.table.of(of.Path()) })
}

// isOpen says whether a shape's type has a name that each call gives a type.
func (r *reader) isOpen(kind string) bool {
	for _, word := range strings.FieldsFunc(kind, func(letter rune) bool { return !unicode.IsLetter(letter) && !unicode.IsDigit(letter) }) {
		for _, one := range r.opens {
			if one.name == word {
				return true
			}
		}
	}
	return false
}

func read(pack *types.Package, path, to string, table *table) {
	file := must(os.Create(to))
	r := &reader{pack: pack, path: path, table: table, out: bufio.NewWriter(file), exprs: map[*types.TypeName]string{}, names: map[*types.TypeName]string{}, taken: map[string]bool{}, open: true, has: map[string]bool{}, record: map[*types.TypeName]bool{}, groups: map[string]bool{}, makes: map[*types.TypeName]bool{}}
	alias := table.of(pack.Path())
	scope := pack.Scope()
	var functions []*types.Func
	var variables, errors []*types.Var
	var constants []*types.Const
	for _, name := range scope.Names() {
		it := scope.Lookup(name)
		if !it.Exported() {
			continue
		}
		switch it := it.(type) {
		case *types.TypeName:
			named, is := types.Unalias(it.Type()).(*types.Named)
			if !is {
				continue
			}
			if named.TypeParams().Len() > 0 || named.TypeArgs().Len() > 0 {
				r.close("", it.Name(), generic)
				continue
			}
			if types.IsInterface(named) && !named.Underlying().(*types.Interface).IsMethodSet() {
				continue
			}
			if of := named.Obj(); r.exprs[of] == "" {
				r.exprs[of] = alias + "." + name
				r.call(of, name)
			}
		case *types.Func:
			functions = append(functions, it)
		case *types.Var:
			if types.Identical(it.Type(), types.Universe.Lookup("error").Type()) {
				errors = append(errors, it)
			} else {
				variables = append(variables, it)
			}
		case *types.Const:
			constants = append(constants, it)
		}
	}
	if len(errors) > 0 {
		r.errors = "names" + strings.TrimPrefix(alias, "p")
		made := "func " + r.errors + "(err error) string {\n\tswitch {\n"
		for _, one := range errors {
			made += fmt.Sprintf("\tcase errors.Is(err, %s.%s):\n\t\treturn %q\n", alias, one.Name(), one.Name())
		}
		table.named = append(table.named, made+"\t}\n\treturn \"\"\n}\n\n")
	}
	own := append([]*types.TypeName{}, r.order...)
	for _, it := range functions {
		r.function("", snake(it.Name()), alias+"."+it.Name(), it.Type().(*types.Signature), nil)
	}
	for _, it := range own {
		r.members(it)
	}
	for _, it := range variables {
		r.value(it.Name(), "variable", "&"+alias+"."+it.Name(), it.Type())
	}
	for _, it := range constants {
		r.constant(it, alias)
	}
	// The types of other packages that this one's functions name come along, and what
	// only those lead to does not.
	r.open = false
	at := len(own)
	finish := func() {
		for ; at < len(r.order); at++ {
			r.members(r.order[at])
		}
		for _, one := range r.order {
			r.becomes(one)
		}
	}
	finish()
	// The types that only functions lead to come last, and only with glue.
	table.late = true
	for len(r.later) > 0 {
		next := r.later[0]
		r.later = r.later[1:]
		next()
		finish()
	}
	table.late = false
	for at := 0; at < len(r.order); at++ {
		r.body(r.order[at])
	}
	must(0, r.out.Flush())
	must(0, file.Close())
}

func (r *reader) say(parts ...string) { fmt.Fprintln(r.out, strings.Join(parts, "\t")) }

func (r *reader) close(on, name, why string) { r.say("closed", on, name, why) }

// call gives a type its name in Lidra.
func (r *reader) call(it *types.TypeName, name string) {
	pack := camel(it.Pkg().Name())
	made := camel(name)
	if isKnown(made) || r.taken[made] {
		if pack == made {
			pack = "Go"
		}
		made = pack + made
	}
	for r.taken[made] || isKnown(made) {
		made += "Kind"
	}
	r.taken[made] = true
	r.names[it] = made
	r.order = append(r.order, it)
}

// typeOf gives a type's name in Lidra, and adds one of another package where it may.
func (r *reader) typeOf(it *types.TypeName) (string, refusal) {
	if name := r.names[it]; name != "" {
		return name, ""
	}
	whole := it.Pkg().Name() + "." + it.Name()
	if !it.Exported() || strings.Contains("/"+it.Pkg().Path()+"/", "/internal/") || strings.HasPrefix(it.Pkg().Path(), "vendor/") {
		return "", refusal(whole + ", a type that its package keeps to itself")
	}
	if !r.open {
		return "", refusal(whole + ", a type of another package")
	}
	r.exprs[it] = r.table.of(it.Pkg().Path()) + "." + it.Name()
	r.call(it, it.Name())
	return r.names[it], ""
}

var streams = map[string]bool{"Reader": true, "ReadCloser": true, "ReadSeeker": true, "ReadSeekCloser": true, "ReaderAt": false, "ByteReader": false, "ByteScanner": false, "RuneReader": false, "RuneScanner": false}

func isFrom(t types.Type, path, name string) bool {
	named, is := types.Unalias(t).(*types.Named)
	return is && named.Obj().Pkg() != nil && named.Obj().Pkg().Path() == path && named.Obj().Name() == name
}

func isError(t types.Type) bool { return types.Identical(t, types.Universe.Lookup("error").Type()) }

// kind gives a type of Go's as Lidra has it.
func (r *reader) kind(t types.Type, gives bool) (string, refusal) {
	t = types.Unalias(t)
	if named, is := t.(*types.Named); is {
		it := named.Obj()
		if isError(t) {
			return "Option<Text>", ""
		}
		if isFrom(t, "time", "Time") {
			return "Time", ""
		}
		if isFrom(t, "time", "Duration") {
			return "Duration", ""
		}
		if reads, is := streams[it.Name()]; is && it.Pkg() != nil && it.Pkg().Path() == "io" {
			if gives && !reads {
				return "", refusal("io." + it.Name())
			}
			return "Bytes", ""
		}
		if isFrom(t, "io", "Writer") {
			return "", "io.Writer inside something else"
		}
		if isFrom(t, "context", "Context") {
			return "", "a context.Context"
		}
		// @spec GO-021
		if isFrom(t, "iter", "Seq") || isFrom(t, "iter", "Seq2") {
			of, why := r.kind(named.TypeArgs().At(0), gives)
			if named.TypeArgs().Len() == 1 {
				if why == "" && strings.Contains(of, "Any") {
					why = "a sequence of anything"
				}
				return "List<" + of + ">", why
			}
			if why == "" && !isKey(named.TypeArgs().At(0)) {
				why = "a sequence of pairs that is no map"
			}
			if why != "" {
				return "", why
			}
			value, why := r.kind(named.TypeArgs().At(1), gives)
			if why == "" && strings.Contains(value, "Any") {
				why = "a sequence of anything"
			}
			return "Map<" + of + ", " + value + ">", why
		}
		if named.TypeArgs().Len() > 0 {
			return "", refusal(types.TypeString(t, types.RelativeTo(r.pack)) + ", a generic type")
		}
		switch under := named.Underlying().(type) {
		case *types.Struct:
			return r.typeOf(it)
		case *types.Interface:
			if under.Empty() {
				return "Any", ""
			}
			return r.typeOf(it)
		case *types.Signature:
			if gives || it.Exported() && r.names[it] != "" {
				return r.typeOf(it)
			}
			return "", "a function"
		}
		t = named.Underlying()
	}
	switch t := t.(type) {
	case *types.Basic:
		switch t.Kind() {
		case types.Bool, types.UntypedBool:
			return "Bool", ""
		case types.String, types.UntypedString:
			return "Text", ""
		case types.Int, types.Int64, types.UntypedInt:
			return "Int", ""
		case types.Int8:
			return "Int8", ""
		case types.Int16:
			return "Int16", ""
		case types.Int32, types.UntypedRune:
			return "Int32", ""
		case types.Uint8:
			return "UInt8", ""
		case types.Uint16:
			return "UInt16", ""
		case types.Uint32:
			return "UInt32", ""
		case types.Uint, types.Uint64, types.Uintptr:
			return "UInt64", ""
		case types.Float64, types.UntypedFloat:
			return "Float", ""
		case types.Float32:
			return "Float32", ""
		}
		return "", refusal(t.String())
	case *types.Slice:
		return r.list(t.Elem(), gives)
	case *types.Array:
		return r.list(t.Elem(), gives)
	case *types.Map:
		key, why := r.kind(t.Key(), gives)
		if why == "" && !isKey(t.Key()) {
			why = "a map whose keys are not simple"
		}
		if why != "" {
			return "", why
		}
		if empty, is := t.Elem().Underlying().(*types.Struct); is && empty.NumFields() == 0 {
			return "Set<" + key + ">", ""
		}
		value, why := r.kind(t.Elem(), gives)
		return "Map<" + key + ", " + value + ">", why
	case *types.Pointer:
		if named, is := types.Unalias(t.Elem()).(*types.Named); is && named.TypeArgs().Len() == 0 {
			if _, is := named.Underlying().(*types.Struct); is && !isFrom(named, "time", "Time") {
				return r.typeOf(named.Obj())
			}
		}
		under := t.Elem().Underlying()
		if _, is := types.Unalias(t.Elem()).(*types.TypeParam); is {
			under = nil
		}
		switch under.(type) {
		case *types.Pointer, *types.Interface, *types.Signature, *types.Chan:
			return "", refusal(r.shown(t))
		case *types.Struct:
			if !isFrom(t.Elem(), "time", "Time") {
				return "", refusal(r.shown(t))
			}
		}
		of, why := r.kind(t.Elem(), gives)
		if strings.Contains(of, "Any") {
			return "", refusal(r.shown(t))
		}
		return "Option<" + of + ">", why
	case *types.Interface:
		if t.Empty() {
			return "Any", ""
		}
		return "", "an interface without a name"
	case *types.Signature:
		return "", "a function"
	case *types.Chan:
		return "", "a channel"
	case *types.TypeParam:
		if one, is := r.opened[t]; is && one.made != nil {
			return r.kind(one.made, gives)
		} else if is {
			return one.name, ""
		}
		return "", "a type that each call would have to name"
	}
	return "", refusal(r.shown(t))
}

// isKey says whether a type can be a map's key in Lidra too.
func isKey(t types.Type) bool {
	_, basic := t.Underlying().(*types.Basic)
	_, open := types.Unalias(t).(*types.TypeParam)
	return basic || open
}

func (r *reader) shown(t types.Type) string { return types.TypeString(t, types.RelativeTo(r.pack)) }

func (r *reader) list(of types.Type, gives bool) (string, refusal) {
	if basic, is := of.Underlying().(*types.Basic); is && basic.Kind() == types.Uint8 {
		return "Bytes", ""
	}
	kind, why := r.kind(of, gives)
	return "List<" + kind + ">", why
}

// isRecord says whether a type is only its fields, each of which crosses.
func (r *reader) isRecord(it *types.TypeName) bool {
	if is, there := r.record[it]; there {
		return is
	}
	r.record[it] = false
	// The answer is the same for every package that names the type.
	defer func(open bool) { r.open = open }(r.open)
	r.open = true
	under, is := it.Type().Underlying().(*types.Struct)
	if !is || under.NumFields() == 0 || types.NewMethodSet(it.Type()).Len() != types.NewMethodSet(types.NewPointer(it.Type())).Len() {
		return false
	}
	for i := range under.NumFields() {
		field := under.Field(i)
		if !field.Exported() || field.Embedded() || !r.isWhole(field.Type()) {
			return false
		}
	}
	r.record[it] = true
	if one := r.exprs[it]; !r.table.records[one] {
		if r.table.late {
			r.table.glue = append(r.table.glue, "record\t"+one+"\n")
		} else {
			r.table.records[one] = true
		}
	}
	return true
}

// isWhole says whether nothing of a value stays in the package.
func (r *reader) isWhole(t types.Type) bool {
	kind, why := r.kind(t, false)
	if why != "" || strings.Contains(kind, "Any") || kind == "Bytes" && types.IsInterface(t) {
		return false
	}
	for {
		t = types.Unalias(t)
		if named, is := t.(*types.Named); is {
			if isFrom(t, "time", "Time") || isError(t) {
				return true
			}
			switch named.Underlying().(type) {
			case *types.Struct:
				return r.isRecord(named.Obj())
			case *types.Interface, *types.Signature:
				return false
			}
			t = named.Underlying()
		}
		switch under := t.(type) {
		case *types.Slice:
			t = under.Elem()
		case *types.Array:
			t = under.Elem()
		case *types.Map:
			t = under.Elem()
			if empty, is := t.Underlying().(*types.Struct); is && empty.NumFields() == 0 {
				return true
			}
		case *types.Pointer:
			t = under.Elem()
		default:
			return true
		}
	}
}

// body says what a type is to a program.
func (r *reader) body(it *types.TypeName) {
	defer func() {
		if it.Pkg() != r.pack {
			r.say("from", r.names[it], shown(it.Pkg().Path()))
		}
	}()
	switch under := it.Type().Underlying().(type) {
	case *types.Struct:
		if !r.isRecord(it) {
			r.say("held", r.names[it])
			return
		}
		r.say("record", r.names[it])
		for i := range under.NumFields() {
			kind, _ := r.kind(under.Field(i).Type(), true)
			r.say("field", snake(under.Field(i).Name()), kind)
		}
	case *types.Signature:
		if r.isMade(it) {
			r.table.stays[r.exprs[it]] = true
		}
		r.say("held", r.names[it])
	case *types.Interface:
		r.say("held", r.names[it])
	}
}

// adds says whether a name is new on its type.
func (r *reader) adds(on, name string) bool {
	key := on + "." + name
	if r.has[key] {
		return false
	}
	r.has[key] = true
	return true
}

// way adds a line to the bridge's table.
func (r *reader) way(on, name, what, code, gives string, nilable bool) {
	r.wayOf(on, name, what, code, gives, nilable, false)
}

// wayOf also says whether it takes a function, which needs glue.
func (r *reader) wayOf(on, name, what, code, gives string, nilable, takes bool) {
	if len(r.opens) > 0 {
		r.wayOpen(name, code, gives, nilable)
		return
	}
	key := name
	if on != "" {
		key = on + "." + name
	}
	number1, number2 := number(r.path+"\x00"+key), number(r.path+"\x00"+key+"?")
	made := fmt.Sprintf("\tcase %d", number1)
	if nilable || strings.HasPrefix(gives, "Option<") {
		made += fmt.Sprintf(", %d", number2)
	}
	made += fmt.Sprintf(": // %s %s\n\t\treturn way{what: %s, %s, name: %q", r.path, key, what, code, key)
	if nilable {
		made += fmt.Sprintf(", maybe: which == %d, gives: %q", number2, gives)
	}
	if r.errors != "" {
		made += ", named: " + r.errors
	}
	made += "}\n"
	switch {
	case takes:
		r.table.glue = append(r.table.glue, "way\t"+r.path+"\t"+key+"\n"+made)
	case r.table.late:
		r.table.glue = append(r.table.glue, "late\n"+made)
	default:
		r.table.ways = append(r.table.ways, made)
	}
}

// wayOpen adds what a generic function would have in the table, for Lidra to fill in with
// the types of each call: $m is its number where nothing may come, and $0 the first type.
// @spec GO-018
func (r *reader) wayOpen(name, code, gives string, nilable bool) {
	made := fmt.Sprintf("way{what: function, %s, name: %q", code, name)
	if nilable {
		made += fmt.Sprintf(", maybe: which == $m, gives: %q", gives)
	}
	if r.errors != "" {
		made += ", named: " + r.errors
	}
	var all []string
	for _, one := range r.opens {
		mark := ""
		if one.compare {
			mark = "="
		}
		all = append(all, one.name+":"+mark+strings.Join(one.can, ","))
	}
	r.table.glue = append(r.table.glue, "open\t"+r.path+"\t"+name+"\t"+strings.Join(all, ";")+"\n"+made+"}\n")
}

// isNilable says whether nothing may come where the shape promises something.
func (r *reader) isNilable(t types.Type, kind string) bool {
	if kind == "Any" || kind == "Bytes" || strings.HasPrefix(kind, "Option<") || strings.HasPrefix(kind, "List<") {
		return false
	}
	switch t.Underlying().(type) {
	case *types.Pointer, *types.Interface, *types.Signature:
		return true
	}
	return false
}

type input struct{ name, how, kind string }

// function offers one function. A method has what it is called on in front.
func (r *reader) function(on, name, code string, is *types.Signature, first *input) {
	if r.has[on+"."+name] {
		return
	}
	whole := code
	r.opened, r.opens = nil, nil
	if all := is.TypeParams(); all.Len() > 0 {
		defer func() { r.opened, r.opens = nil, nil }()
		if why := r.openAll(all); why != "" {
			r.adds(on, name)
			r.close(on, name, "it takes "+string(why))
			return
		}
		var codes []string
		for i := range all.Len() {
			codes = append(codes, r.opened[all.At(i)].code)
		}
		whole += "[" + strings.Join(codes, ", ") + "]"
	}
	takes := false
	for i := range is.Params().Len() {
		takes = takes || r.isGiven(is.Params().At(i).Type()) && !(is.Variadic() && i == is.Params().Len()-1)
	}
	if takes && !r.table.late {
		open := r.open
		r.later = append(r.later, func() {
			defer func(was bool) { r.open = was }(r.open)
			r.open = open
			r.function(on, name, code, is, first)
		})
		return
	}
	var inputs []input
	names := map[string]bool{}
	if first != nil {
		inputs = append(inputs, *first)
		names[first.name] = true
	}
	writers, short := 0, ""
	// The only list that is given, by its place, or -1 where there are several.
	list, kindOfList := 0, ""
	for i := range is.Params().Len() {
		param := is.Params().At(i)
		if isFrom(param.Type(), "context", "Context") {
			continue
		}
		how, kind, why := "needed", "Bytes", refusal("")
		if isFrom(param.Type(), "io", "Writer") {
			how = "out"
			writers++
		} else if is.Variadic() && i == is.Params().Len()-1 {
			how = "each"
			kind, why = r.kind(param.Type().(*types.Slice).Elem(), false)
		} else if r.isGiven(param.Type()) {
			kind, why = r.given(param.Type())
		} else {
			kind, why = r.kind(param.Type(), false)
		}
		if why != "" && how == "each" {
			// Go is content with none of them.
			short = ", short: true"
			continue
		}
		if why != "" {
			r.adds(on, name)
			r.close(on, name, "it takes "+string(why))
			return
		}
		own := param.Name()
		if own == "" || own == "_" {
			own = kind
			if strings.HasPrefix(kind, "fn(") {
				own = "run"
			} else if strings.ContainsAny(kind, "<") {
				own = "values"
			}
		}
		own = snake(own)
		for count := 2; names[own]; count++ {
			own = snake(param.Name()+camel(kind)) + strconv.Itoa(count)
		}
		names[own] = true
		inputs = append(inputs, input{own, how, kind})
		if how == "needed" && strings.HasPrefix(kind, "List<") && !isFrom(param.Type(), "iter", "Seq") {
			if list != 0 {
				list = -1
			} else {
				list, kindOfList = i+1, kind
			}
		}
	}
	var results []*types.Var
	for i := range is.Results().Len() {
		results = append(results, is.Results().At(i))
	}
	if last := len(results) - 1; last >= 0 && isError(results[last].Type()) {
		results = results[:last]
	}
	if writers > 0 {
		for _, result := range results {
			if basic, is := result.Type().Underlying().(*types.Basic); !is || basic.Info()&types.IsInteger == 0 {
				writers = 2
			}
		}
		if writers > 1 {
			r.adds(on, name)
			r.close(on, name, "it takes an io.Writer and gives more than what is written")
			return
		}
		r.offer(on, name, false, inputs, "")
		r.wayOf(on, name, "function", "it: "+whole+", out: true"+short, "", false, takes)
		return
	}
	gives, more, nilable := "", "", false
	if on == "" && first == nil && is.Results().Len() == 0 {
		// @spec GO-022
		if list > 0 {
			gives, more = kindOfList, ", back: "+strconv.Itoa(list)
		}
		for _, one := range inputs {
			if list == 0 && len(r.opens) > 0 && strings.HasPrefix(one.kind, "Map<") {
				r.adds(on, name)
				r.close(on, name, "it changes a map, and Lidra's maps do not change")
				return
			}
		}
	}
	if len(results) == 2 && (results[1].Name() == "" || results[1].Name() == "ok") && types.Identical(results[1].Type(), types.Typ[types.Bool]) {
		kind, why := r.kind(results[0].Type(), true)
		if why == "" && !strings.Contains(kind, "Any") {
			gives, more = "Option<"+kind+">", ", ok: true"
			results = nil
		}
	}
	var kinds []string
	for _, result := range results {
		kind, why := r.kind(result.Type(), true)
		if why == "" && len(results) > 1 && strings.Contains(kind, "Any") {
			why = "a value of any type together with another"
		}
		if why != "" {
			r.adds(on, name)
			r.close(on, name, "it gives "+string(why))
			return
		}
		kinds = append(kinds, anything(kind))
	}
	if len(kinds) == 1 {
		gives, nilable = kinds[0], r.isNilable(results[0].Type(), kinds[0])
	}
	if len(kinds) > 1 {
		for _, kind := range kinds {
			if r.isOpen(kind) {
				r.adds(on, name)
				r.close(on, name, "it gives several things, and one is of a type that each call would have to name")
				return
			}
		}
		gives = r.group(on, name, results, kinds)
	}
	r.offer(on, name, false, inputs, gives)
	r.wayOf(on, name, "function", "it: "+whole+more+short, gives, nilable, takes)
}

// isGiven says whether a program gives a function of its own here.
func (r *reader) isGiven(t types.Type) bool {
	if _, is := t.Underlying().(*types.Signature); !is {
		return false
	}
	named, is := types.Unalias(t).(*types.Named)
	return !is || named.TypeArgs().Len() == 0 && !r.isMade(named.Obj())
}

// isMade says whether a function of the package that a type of functions is from gives
// one, as WithTimeout gives an option. Such a type stays in the package.
func (r *reader) isMade(it *types.TypeName) bool {
	if made, known := r.makes[it]; known {
		return made
	}
	gives := func(t types.Type) bool {
		is, able := t.(*types.Signature)
		if !able {
			return false
		}
		for i := range is.Results().Len() {
			if named, is := types.Unalias(is.Results().At(i).Type()).(*types.Named); is && named.Obj() == it {
				return true
			}
		}
		return false
	}
	made := false
	if it.Pkg() != nil {
		for _, name := range it.Pkg().Scope().Names() {
			one := it.Pkg().Scope().Lookup(name)
			if _, is := one.(*types.Func); is && one.Exported() {
				made = made || gives(one.Type())
			}
		}
	}
	r.makes[it] = made
	return made
}

// given gives the shape of a function that the program gives.
func (r *reader) given(t types.Type) (string, refusal) {
	is := t.Underlying().(*types.Signature)
	var kinds []string
	for i := range is.Params().Len() {
		kind, why := r.kind(is.Params().At(i).Type(), true)
		if _, takes := is.Params().At(i).Type().Underlying().(*types.Signature); takes {
			why = "a function"
		}
		if why != "" {
			return "", "a function that takes " + why
		}
		kinds = append(kinds, anything(kind))
	}
	// Two or more are told apart by their names.
	if len(kinds) > 1 {
		named := map[string]bool{}
		for i := range kinds {
			named[snake(is.Params().At(i).Name())] = is.Params().At(i).Name() != "" && is.Params().At(i).Name() != "_"
		}
		all := len(named) == len(kinds)
		for _, has := range named {
			all = all && has
		}
		for i := range kinds {
			name := "value" + strconv.Itoa(i+1)
			if all {
				name = snake(is.Params().At(i).Name())
			} else if i < len(places) {
				name = places[i]
			}
			kinds[i] = name + ": " + kinds[i]
		}
	}
	results := is.Results()
	count := results.Len()
	if count > 0 && isError(results.At(count-1).Type()) {
		count--
	}
	gives := ""
	if count > 1 {
		return "", "a function that gives several things"
	}
	if count == 1 {
		kind, why := r.kind(results.At(0).Type(), false)
		if _, gives := results.At(0).Type().Underlying().(*types.Signature); gives {
			why = "a function"
		}
		if why != "" {
			return "", "a function that gives " + why
		}
		gives = " -> " + kind
	}
	return "fn(" + strings.Join(kinds, ", ") + ")" + gives, ""
}

// places names what has no name of its own.
var places = []string{"first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth"}

// group makes a record for a few results together.
func (r *reader) group(on, name string, results []*types.Var, kinds []string) string {
	made := camel(strings.ReplaceAll(name, "_", " ")) + "Result"
	if r.taken[made] {
		made = on + made
	}
	for r.taken[made] || isKnown(made) {
		made += "Parts"
	}
	r.taken[made] = true
	r.say("record", made)
	named := true
	for _, result := range results {
		named = named && result.Name() != "" && result.Name() != "_"
	}
	for i, kind := range kinds {
		field := "value" + strconv.Itoa(i+1)
		if named {
			field = snake(results[i].Name())
		} else if i < len(places) {
			field = places[i]
		}
		r.say("field", field, kind)
	}
	return made
}

// anything gives what a program gets where part of a type says nothing: all of it as Any.
func anything(kind string) string {
	if strings.Contains(kind, "Any") && !strings.ContainsAny(strings.NewReplacer("List<", "", "Map<", "", ">", "", ", ", "", "Text", "", "Any", "").Replace(kind), "<") {
		return "Any"
	}
	return kind
}

func (r *reader) offer(on, name string, of bool, inputs []input, gives string) {
	r.adds(on, name)
	r.say("shape", on, strconv.FormatBool(of), name)
	if len(r.opens) > 0 {
		parts := []string{"generics"}
		for _, one := range r.opens {
			parts = append(parts, one.name)
		}
		r.say(parts...)
	}
	for _, one := range inputs {
		r.say("input", one.name, one.how, one.kind)
	}
	r.say("gives", gives)
}

func (r *reader) value(name, what, code string, t types.Type) {
	own := snake(name)
	if r.has["."+own] {
		return
	}
	kind, why := r.kind(t, true)
	if why == "" && kind == "Bytes" && types.IsInterface(t) {
		why = "a stream that may not end"
	}
	if why != "" {
		r.adds("", own)
		r.close("", own, "it is "+string(why))
		return
	}
	kind = anything(kind)
	r.offer("", own, false, nil, kind)
	r.way("", own, what, "it: "+code, kind, r.isNilable(t, kind))
}

func (r *reader) constant(it *types.Const, alias string) {
	code := alias + "." + it.Name()
	t := it.Type()
	if basic, is := t.(*types.Basic); is {
		switch basic.Kind() {
		case types.UntypedInt:
			t = types.Typ[types.Int64]
			if _, fits := constant.Int64Val(it.Val()); !fits {
				t = types.Typ[types.Uint64]
				if _, fits := constant.Uint64Val(it.Val()); !fits {
					r.adds("", snake(it.Name()))
					r.close("", snake(it.Name()), "it is a number that does not fit in 64 bits")
					return
				}
			}
			code = t.String() + "(" + code + ")"
		case types.UntypedFloat:
			code = "float64(" + code + ")"
		}
	}
	r.value(it.Name(), "constant", code, t)
}

// members offers the methods and the fields of a type.
func (r *reader) members(it *types.TypeName) {
	expr, name := r.exprs[it], r.names[it]
	t := it.Type()
	set := types.NewMethodSet(t)
	on, first, prefix, code := name, (*input)(nil), "", expr
	under, isStruct := t.Underlying().(*types.Struct)
	_, isInterface := t.Underlying().(*types.Interface)
	_, isFunction := t.Underlying().(*types.Signature)
	record := isStruct && r.isRecord(it)
	switch {
	case isStruct && !record:
		set = types.NewMethodSet(types.NewPointer(t))
		code = "(*" + expr + ")"
	case !isStruct && !isInterface && !isFunction:
		// Such a type is what it is made of, so its methods are functions.
		kind, why := r.kind(t, false)
		if why != "" || it.Pkg() != r.pack {
			return
		}
		on, first, prefix = "", &input{"value", "needed", kind}, snake(it.Name())+"_"
	}
	for i := range set.Len() {
		method, is := set.At(i).Obj().(*types.Func)
		if !is || !method.Exported() {
			continue
		}
		own := method.Name()
		signature := set.At(i).Type().(*types.Signature)
		if own == "Read" && !record && signature.Params().Len() == 1 && isStreamRead(signature) {
			if pointer := strings.TrimSuffix(strings.TrimPrefix(code, "("), ")"); on != "" && r.adds(on, "read_all") {
				r.offer(on, "read_all", false, nil, "Bytes")
				r.way(on, "read_all", "function", "it: func(it "+pointer+") ([]byte, error) { return io.ReadAll(it) }", "Bytes", false)
			}
			r.close(on, "read", "it fills a slice that it is given. read_all gives everything")
			continue
		}
		_, isMap := t.Underlying().(*types.Map)
		if on == "" && isMap && signature.Results().Len() == 0 {
			r.close("", prefix+snake(own), "it changes a map, and Lidra's maps do not change")
			continue
		}
		name := prefix + strings.TrimSuffix(snake(own), "_") + reserved(prefix, own)
		if own == "String" && signature.Params().Len() == 0 && signature.Results().Len() == 1 {
			name = prefix + "to_text"
		}
		r.function(on, name, code+"."+own, signature, first)
	}
	if !isStruct || record {
		return
	}
	if it.Pkg() != r.pack && !r.isOwn(it) && r.names[it] == "" {
		return
	}
	var fields []input
	var theirs []string
	for i := range under.NumFields() {
		field := under.Field(i)
		if !field.Exported() {
			continue
		}
		own := snake(field.Name())
		at := fmt.Sprintf("of: reflect.TypeFor[%s](), fields: []string{%q}", expr, field.Name())
		if kind, why := r.kind(field.Type(), true); why != "" {
			if r.adds(name, own) {
				r.close(name, own, "it is "+string(why))
			}
		} else if !r.has[name+"."+own] {
			kind = anything(kind)
			r.offer(name, own, false, nil, kind)
			r.way(name, own, "getter", at, kind, r.isNilable(field.Type(), kind))
		}
		if set := "set_" + strings.TrimSuffix(own, "_"); r.isGiven(field.Type()) && !r.has[name+"."+set] {
			later := func() {
				defer func(was bool) { r.open = was }(r.open)
				r.open = true
				if kind, why := r.given(field.Type()); why == "" {
					r.offer(name, set, false, []input{{own, "needed", kind}}, "")
					r.wayOf(name, set, "setter", at, "", false, true)
				}
			}
			r.later = append(r.later, later)
			continue
		}
		kind, why := r.kind(field.Type(), false)
		if why != "" || strings.Contains(kind, "Any") {
			continue
		}
		if set := "set_" + strings.TrimSuffix(own, "_"); !r.has[name+"."+set] {
			r.offer(name, set, false, []input{{own, "needed", kind}}, "")
			r.way(name, set, "setter", at, "", false)
		}
		if !strings.HasPrefix(kind, "Option<") {
			kind = "Option<" + kind + ">"
		}
		fields = append(fields, input{own, "needed", kind})
		theirs = append(theirs, strconv.Quote(field.Name()))
	}
	if !r.has[name+".new"] {
		r.offer(name, "new", true, fields, name)
		r.way(name, "new", "maker", fmt.Sprintf("of: reflect.TypeFor[%s](), fields: []string{%s}", expr, strings.Join(theirs, ", ")), "", false)
	}
}

// reserved gives back the mark of a word that Lidra has, where nothing stands in front.
func reserved(prefix, own string) string {
	if made := snake(own); prefix == "" && strings.HasSuffix(made, "_") {
		return "_"
	}
	return ""
}

func (r *reader) isOwn(it *types.TypeName) bool {
	return strings.HasPrefix(r.exprs[it], r.table.of(r.pack.Path())+".")
}

func isStreamRead(is *types.Signature) bool {
	slice, isSlice := is.Params().At(0).Type().(*types.Slice)
	return isSlice && types.Identical(slice.Elem(), types.Typ[types.Byte]) && is.Results().Len() == 2 && isError(is.Results().At(1).Type())
}

// becomes offers a type as each interface that it fits, since a program's types do not
// stand for one another by themselves.
func (r *reader) becomes(it *types.TypeName) {
	own := it.Type()
	code := r.exprs[it]
	switch own.Underlying().(type) {
	case *types.Struct:
		if r.isRecord(it) {
			return
		}
		own, code = types.NewPointer(own), "*"+code
	case *types.Interface:
	default:
		return
	}
	for _, other := range r.order {
		is, able := other.Type().Underlying().(*types.Interface)
		if other == it || !able || is.Empty() || !types.Implements(own, is) {
			continue
		}
		name := "as_" + strings.TrimSuffix(snake(r.names[other]), "_")
		if r.has[r.names[it]+"."+name] {
			continue
		}
		r.offer(r.names[it], name, false, nil, r.names[other])
		r.way(r.names[it], name, "function", fmt.Sprintf("it: func(it %s) %s { return it }", code, r.exprs[other]), r.names[other], false)
	}
}
