// Package fixture reads the tab-separated fixture files of tests/fixtures.
package fixture

import (
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

// Table is the content of a fixture file.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips the lines that start with '#', takes the first other line as the column names,
// and refuses a row with another field count.
func Read(path string) (*Table, error) {
	text, err := os.ReadFile(path) //nolint:gosec // the path comes from the tests of this module
	if err != nil {
		return nil, err
	}
	table := &Table{}
	for i, line := range strings.Split(strings.TrimRight(string(text), "\r\n"), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(strings.TrimSuffix(line, "\r"), "\t")
		switch {
		case table.Columns == nil:
			table.Columns = fields
		case len(fields) != len(table.Columns):
			return nil, fmt.Errorf("%s:%d: %d fields, want %d", path, i+1, len(fields), len(table.Columns))
		default:
			table.Rows = append(table.Rows, fields)
		}
	}
	return table, nil
}

// Col is the index of the column name, or -1 if there is no such column.
func (t *Table) Col(name string) int { return slices.Index(t.Columns, name) }

// Float reads a number field. The field "-" means no value: ok is false.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats reads a comma-separated list of numbers. The field "-" gives no values.
func Floats(field string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	parts := strings.Split(field, ",")
	values := make([]float64, len(parts))
	for i, part := range parts {
		var err error
		if values[i], err = strconv.ParseFloat(part, 64); err != nil {
			return nil, err
		}
	}
	return values, nil
}
