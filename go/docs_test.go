package roots

import (
	"io/fs"
	"os"
	"strings"
	"testing"
)

func readText(t *testing.T, dir, name string) string {
	t.Helper()
	b, err := fs.ReadFile(os.DirFS(dir), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

// marked returns the code parts between docs:start and docs:end, indentation removed.
func marked(src string) []string {
	var parts []string
	var cur []string
	in := false
	for _, line := range strings.Split(src, "\n") {
		switch trimmed := strings.TrimSpace(line); {
		case trimmed == "// docs:start":
			in, cur = true, make([]string, 0, 16)
		case trimmed == "// docs:end":
			in = false
			parts = append(parts, strings.Join(cur, "\n"))
		case in:
			cur = append(cur, strings.TrimPrefix(line, "\t"))
		}
	}
	return parts
}

// outputOf returns the lines of the // Output: block of the named example.
func outputOf(src, name string) []string {
	_, rest, _ := strings.Cut(src, "func "+name+"() {")
	rest, _, _ = strings.Cut(rest, "\n}\n")
	_, block, _ := strings.Cut(rest, "// Output:\n")
	lines := make([]string, 0, 4)
	for _, line := range strings.Split(strings.TrimSpace(block), "\n") {
		lines = append(lines, strings.TrimPrefix(strings.TrimSpace(line), "// "))
	}
	return lines
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	src := readText(t, ".", "example_test.go")
	parts := marked(src)
	if len(parts) != 2 {
		t.Fatalf("want 2 marked parts, got %d", len(parts))
	}
	for _, part := range parts {
		if !strings.Contains(doc, "```go\n"+part+"\n```") {
			t.Errorf("docs/go.md has no go block with this code:\n%s", part)
		}
	}
	_, after, ok := strings.Cut(doc, "<!-- expected output of go/example_test.go -->\n```text\n")
	if !ok {
		t.Fatal("docs/go.md has no marker line and text block")
	}
	block, _, _ := strings.Cut(after, "```")
	got := strings.Split(strings.TrimSuffix(block, "\n"), "\n")
	want := append(outputOf(src, "ExampleBrent"), outputOf(src, "Example_errors")...)
	if len(got) != len(want) {
		t.Fatalf("docs/go.md has %d output lines, want %d", len(got), len(want))
	}
	for i := range want {
		if got[i] != want[i] {
			t.Errorf("output line %d of docs/go.md is %q, want %q", i+1, got[i], want[i])
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	names := []string{
		"Bisect", "Brent", "TOMS748", "Chandrupatla", "ITP", "Ridders",
		"Newton", "Halley", "ExpandBracket", "DefaultOptions",
	}
	for _, name := range names {
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md does not name %s", name)
		}
	}
}
