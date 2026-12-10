package roots

import (
	"io/fs"
	"os"
	"regexp"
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

func TestReadmeSections(t *testing.T) {
	doc := readText(t, ".", "README.md")
	pos := 0
	for _, h := range []string{
		"# roots\n", "## Install\n", "## Example\n", "## Functions\n", "## Errors\n",
		"## Accuracy\n", "## Versions\n", "## Documentation\n", "## Licence\n",
	} {
		i := strings.Index(doc[pos:], h)
		if i < 0 {
			t.Fatalf("README.md has no heading %q in order", strings.TrimSpace(h))
		}
		pos += i + len(h)
	}
	badge := "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/roots.svg)](https://pkg.go.dev/ricemath.com/roots)"
	if !strings.Contains(doc, badge) {
		t.Error("README.md has no badge")
	}
}

func TestReadmeExampleAndOutput(t *testing.T) {
	doc := readText(t, ".", "README.md")
	src := readText(t, ".", "example_test.go")
	_, after, _ := strings.Cut(doc, "```go\n")
	code, _, _ := strings.Cut(after, "\n```")
	skip := map[string]bool{
		"package main": true, "func main() {": true, "}": true, "": true, "import (": true, ")": true,
		"\t\"fmt\"": true, "\t\"ricemath.com/roots\"": true,
	}
	var got, want []string
	for _, l := range strings.Split(code, "\n") {
		if !skip[l] {
			got = append(got, strings.TrimPrefix(l, "\t"))
		}
	}
	for _, l := range strings.Split(marked(src)[0], "\n") {
		if l != "" {
			want = append(want, l)
		}
	}
	if strings.Join(got, "\n") != strings.Join(want, "\n") {
		t.Errorf("README.md example differs from example_test.go:\n%s\nwant:\n%s",
			strings.Join(got, "\n"), strings.Join(want, "\n"))
	}
	_, after, ok := strings.Cut(doc, "```text\n")
	if !ok {
		t.Fatal("README.md has no text block")
	}
	block, _, _ := strings.Cut(after, "```")
	out := strings.Split(strings.TrimSuffix(block, "\n"), "\n")
	wantOut := outputOf(src, "ExampleBrent")
	if len(out) != len(wantOut) {
		t.Fatalf("README.md has %d output lines, want %d", len(out), len(wantOut))
	}
	for i := range wantOut {
		if out[i] != wantOut[i] {
			t.Errorf("output line %d of README.md is %q, want %q", i+1, out[i], wantOut[i])
		}
	}
}

func TestGoDocsLinks(t *testing.T) {
	linkRE := regexp.MustCompile(`\]\(([^)]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range linkRE.FindAllStringSubmatch(readText(t, ".", name), -1) {
			l := m[1]
			if strings.HasPrefix(l, "https://") {
				continue
			}
			if strings.Contains(l, "://") || strings.HasPrefix(l, "/") || strings.HasPrefix(l, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, l)
				continue
			}
			target, _, _ := strings.Cut(l, "#")
			if _, err := os.Stat(target); err != nil {
				t.Errorf("%s: link %q: %v", name, l, err)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	doc := readText(t, ".", "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(doc)
	if m == nil || m[1] != Version {
		t.Fatalf("top version of CHANGELOG.md is %v, want %s", m, Version)
	}
	if !strings.Contains(doc, "go/v<version>") {
		t.Error("CHANGELOG.md does not name the tag form go/v<version>")
	}
}

func TestNoReplaceLine(t *testing.T) {
	bad := []string{"replace ricemath.com/roots", "github.com/ricemath/ricemath-roots-rust/go"}
	err := fs.WalkDir(os.DirFS("."), ".", func(p string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() || p == "docs_test.go" {
			return err
		}
		if !strings.HasSuffix(p, ".md") && !strings.HasSuffix(p, ".go") && !strings.HasSuffix(p, ".mod") {
			return nil
		}
		b, err := fs.ReadFile(os.DirFS("."), p)
		for _, s := range bad {
			if strings.Contains(string(b), s) {
				t.Errorf("%s names %q", p, s)
			}
		}
		return err
	})
	if err != nil {
		t.Fatal(err)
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
