package text

import (
	"fmt"
	"testing"
)

func TestWorks(t *testing.T) {
	// @mara verifies REQ-NAMED
	t.Run("first", func(t *testing.T) {
		t.Run("deep", func(t *testing.T) {})
	})
	t.Run("second/part", func(t *testing.T) {})
}

// @mara verifies REQ-SKIPPED
func TestPrints(t *testing.T) {
	t.Run("on paper", func(t *testing.T) { t.Skip("no printer") })
}

// @mara verifies REQ-BOTH
func TestBoth(t *testing.T) {}

// @mara verifies REQ-OTHERS
func Example() {
	fmt.Println("a note")
	// Output: a note
}

// @mara verifies REQ-OTHERS
func FuzzParse(f *testing.F) {
	f.Add("a note")
	f.Fuzz(func(t *testing.T, text string) {})
}
