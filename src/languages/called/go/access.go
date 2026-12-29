
// steps is what narrowed a kind of access, one after the other. Without any it is all of
// it, and nil is none.
type steps []step

type step struct {
	how  byte
	what string
}

func (of steps) and(how byte, what string) steps {
	if of == nil {
		return nil
	}
	return append(of[:len(of):len(of)], step{how, what})
}

func putSteps(to *out, of steps, name string) {
	if of == nil {
		panic("it was given a " + name + " that gives no access: start from All" + name)
	}
	to.count(len(of))
	for _, step := range of {
		to.bytes = append(to.bytes, step.how)
		putText(to, step.what)
	}
}
