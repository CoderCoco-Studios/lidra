
// Some gives a pointer to a value, for what can be left out.
func Some[T any](value T) *T {
	return &value
}
