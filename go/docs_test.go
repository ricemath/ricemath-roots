package roots

import (
	"io/fs"
	"os"
	"os/exec"
	"regexp"
	"strings"
	"testing"
)

func readText(t *testing.T, name string) string {
	t.Helper()
	b, err := fs.ReadFile(os.DirFS("."), name)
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

// checkText compares the first text block of doc after marker with want.
func checkText(t *testing.T, name, doc, marker string, want []string) {
	t.Helper()
	_, after, ok := strings.Cut(doc, marker)
	if !ok {
		t.Fatalf("%s has no %q", name, marker)
	}
	block, _, _ := strings.Cut(after, "```")
	got := strings.Split(strings.TrimSuffix(block, "\n"), "\n")
	if len(got) != len(want) {
		t.Fatalf("%s has %d output lines, want %d", name, len(got), len(want))
	}
	for i := range want {
		if got[i] != want[i] {
			t.Errorf("output line %d of %s is %q, want %q", i+1, name, got[i], want[i])
		}
	}
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	src := readText(t, "example_test.go")
	parts := marked(src)
	if len(parts) != 2 {
		t.Fatalf("want 2 marked parts, got %d", len(parts))
	}
	for _, part := range parts {
		if !strings.Contains(doc, "```go\n"+part+"\n```") {
			t.Errorf("docs/go.md has no go block with this code:\n%s", part)
		}
	}
	want := append(outputOf(src, "ExampleBrent"), outputOf(src, "Example_errors")...)
	checkText(t, "docs/go.md", doc, "<!-- expected output of go/example_test.go -->\n```text\n", want)
}

func TestReadmeSections(t *testing.T) {
	doc := readText(t, "README.md")
	pos := 0
	for _, h := range []string{
		"# roots, for Go\n", "## Install\n", "## Quick start\n", "## Functions\n", "## Errors\n",
		"## Number types\n", "## Accuracy\n", "## Release notes\n", "## Help\n",
		"## Technical notes\n", "<!-- user-page -->",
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
	doc := readText(t, "README.md")
	src := readText(t, "example_test.go")
	_, after, _ := strings.Cut(doc, "```go\n")
	code, _, _ := strings.Cut(after, "\n```")
	_, body, _ := strings.Cut(code, "func main() {\n")
	body = strings.TrimSuffix(body, "}")
	want := strings.TrimSpace(marked(src)[0])
	if got := strings.TrimSpace(strings.ReplaceAll(body, "\n\t", "\n")); got != want {
		t.Errorf("README.md example differs from example_test.go:\n%s\nwant:\n%s", got, want)
	}
	checkText(t, "README.md", doc, "```text\n", outputOf(src, "ExampleBrent"))
}

func TestGoDocsLinks(t *testing.T) {
	linkRE := regexp.MustCompile(`\]\(([^)]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := regexp.MustCompile("(?s)```.*?```|`[^`\n]*`").ReplaceAllString(readText(t, name), "")
		for _, m := range linkRE.FindAllStringSubmatch(text, -1) {
			l := m[1]
			if strings.HasPrefix(l, "https://") {
				continue
			}
			if strings.Contains(l, "://") || strings.HasPrefix(l, "/") || strings.HasPrefix(l, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, l)
				continue
			}
			if strings.HasPrefix(l, "#") {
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
	doc := readText(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(doc)
	if len(m) < 2 || m[1] != Version {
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

// readmeBlocks returns each go block of go/README.md and the text block that follows it.
func readmeBlocks(doc string) [][2]string {
	var out [][2]string
	rest := doc
	for {
		_, after, ok := strings.Cut(rest, "```go\n")
		if !ok {
			return out
		}
		var code, want string
		code, after, _ = strings.Cut(after, "\n```\n")
		_, after, _ = strings.Cut(after, "```text\n")
		want, rest, _ = strings.Cut(after, "\n```\n")
		out = append(out, [2]string{code, want})
	}
}

// TestReadmeExamplesRun runs each example of README.md and compares its output with the page.
// A block that starts with "package main" is a program. Another block is the body of main.
func TestReadmeExamplesRun(t *testing.T) {
	blocks := readmeBlocks(readText(t, "README.md"))
	if len(blocks) < 15 {
		t.Fatalf("README.md has %d examples, want at least 15", len(blocks))
	}
	dir, err := os.MkdirTemp(".", "_doccheck")
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if err := os.RemoveAll(dir); err != nil {
			t.Error(err)
		}
	}()
	for i, b := range blocks {
		src := b[0]
		if !strings.HasPrefix(src, "package main") {
			src = "package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\t\"ricemath.com/roots\"\n)\n\n" +
				"var _ = errors.Is\n\nfunc main() {\n\t" + strings.ReplaceAll(src, "\n", "\n\t") + "\n}\n"
		}
		if err := os.WriteFile(dir+"/main.go", []byte(src), 0o600); err != nil {
			t.Fatal(err)
		}
		cmd := exec.Command("go", "run", "main.go")
		cmd.Dir = dir
		out, err := cmd.CombinedOutput()
		if err != nil {
			t.Errorf("example %d does not run: %v\n%s", i+1, err, out)
			continue
		}
		if got := strings.TrimSuffix(string(out), "\n"); got != b[1] {
			t.Errorf("example %d prints:\n%s\nthe page shows:\n%s", i+1, got, b[1])
		}
	}
}
