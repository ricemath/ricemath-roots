package roots

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot returns the parent folder of the folder that holds go.mod, found upward from the
// working folder.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		up := filepath.Dir(dir)
		if up == dir {
			t.Fatal("go.mod not found")
		}
		dir = up
	}
}

// missing fails the test in the repository gate and skips it elsewhere.
func missing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: not found", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads a file by its path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(repoRoot(t), filepath.FromSlash(rel)))
	if err != nil {
		missing(t, rel)
	}
	return data
}

// repoDir opens a folder by its path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	if info, err := os.Stat(path); err != nil || !info.IsDir() {
		missing(t, rel)
	}
	return os.DirFS(path)
}
