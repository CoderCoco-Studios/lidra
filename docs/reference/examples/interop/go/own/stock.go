// Package stock keeps what a shop has.
package stock

import (
	"errors"
	"fmt"
	"strings"
)

// ErrSoldOut is given when nothing is left.
var ErrSoldOut = errors.New("sold out")

// Item is plain data: every field is public.
type Item struct {
	Name  string
	Count int
}

// Shelf keeps something private, so it stays in Go.
type Shelf struct {
	Label string
	items map[string]int
}

func NewShelf(label string) *Shelf { return &Shelf{Label: label, items: map[string]int{}} }

func (s *Shelf) Put(item Item)             { s.items[item.Name] += item.Count }
func (s *Shelf) Count(name string) (int, bool) { count, ok := s.items[name]; return count, ok }
func (s *Shelf) Take(name string) (Item, error) {
	if s.items[name] == 0 {
		return Item{}, fmt.Errorf("taking %s: %w", name, ErrSoldOut)
	}
	s.items[name]--
	return Item{Name: name, Count: 1}, nil
}
func (s *Shelf) String() string { return fmt.Sprintf("%s (%d kinds)", s.Label, len(s.items)) }

// Find gives nil when the shelf has no such item.
func (s *Shelf) Find(name string) *Shelf {
	if _, ok := s.items[name]; !ok {
		return nil
	}
	return s
}

func Joined(between string, words ...string) string { return strings.Join(words, between) }
func Split(text string) (name, rest string)     { name, rest, _ = strings.Cut(text, " "); return }
func GiveUp(why string) int                      { panic("it is " + why) }
