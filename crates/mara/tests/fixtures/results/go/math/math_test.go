package math

import (
	"os"
	"testing"
)

func TestMain(m *testing.M) {
	os.Exit(m.Run())
}

func check(t *testing.T, got, want int) {
	t.Helper()
	if got != want {
		t.Fatalf("got %d, want %d", got, want)
	}
}

// @mara verifies REQ-SAME
func TestWorks(t *testing.T) {
	check(t, 1+1, 2)
}

// @mara verifies REQ-TABLE
func TestAdds(t *testing.T) {
	for _, row := range []struct {
		name string
		want int
	}{{"small", 2}, {"too large", 3}} {
		t.Run(row.name, func(t *testing.T) {
			check(t, 1+1, row.want)
		})
	}
}

// @mara verifies REQ-HELPER
func help(t *testing.T) {
	check(t, 1, 1)
}
