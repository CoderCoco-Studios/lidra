
// Pair is a key of a map with its value.
type Pair[K, V any] struct {
	Key   K
	Value V
}

func putMap[K, V any](to *out, it []Pair[K, V], key func(*out, K), value func(*out, V)) {
	to.count(len(it))
	for _, pair := range it {
		key(to, pair.Key)
		value(to, pair.Value)
	}
}

func takeMap[K, V any](from *in, key func(*in) K, value func(*in) V) []Pair[K, V] {
	it := make([]Pair[K, V], from.count())
	for at := range it {
		it[at].Key = key(from)
		it[at].Value = value(from)
	}
	return it
}
