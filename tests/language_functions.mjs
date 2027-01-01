// Given controlled language sources, exercise the checker without running a solver.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const program = String.raw`
import importlib.util
from pathlib import Path
from tempfile import TemporaryDirectory

spec = importlib.util.spec_from_file_location('checker', 'tools/check_language_functions.py')
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)
with TemporaryDirectory() as directory:
    root = Path(directory)
    (root / 'capi/include').mkdir(parents=True)
    (root / 'capi/include/ricemath_roots.h').write_text('int rm_roots_bisect(void);')
    (root / 'go').mkdir()
    (root / 'go/roots.go').write_text('func Bisect() {}')
    all_names = checker.functions(root)
    have = {'go': checker.names(root, 'go')}
    assert all_names == ['bisect'], all_names
    assert checker.self_test(all_names, have) == []
    assert checker.self_test(all_names, {'go': set()}) == ['self-test: go: no function was found']
    (root / 'go/roots_test.go').write_text('func Hidden() {}')
    assert 'hidden' not in checker.names(root, 'go')
    assert 'polynomialrooterrorsf32' in checker.spellings('polynomial_errors_f32')
    assert 'bisectuf32' in checker.spellings('bisect_u_f32')
    (root / 'docs').mkdir()
    (root / checker.TABLE).write_text(
        '| language | function | reason |\n'
        '| --- | --- | --- |\n'
        '| go | bisect_f32 | generic type |\n'
        '| go | bisect |\n'
        '| unknown | bisect | other language |\n')
    assert checker.exceptions(root) == [('go', 'bisect_f32', 'generic type')]
    assert checker.check({('go', 'bisect')}, [('go', 'bisect', 'later')], set()) == [
        'go: bisect: this is no reason: later']
    assert checker.check(set(), [('go', 'bisect', 'the name is Bisect')], set()) == [
        'go: bisect: the exception is not necessary']
    assert not checker.check({('go', 'bisect_f32')}, [('go', '*_f32', 'generic type')], set())
    assert checker.check(checker.absent(all_names, {'go': set()}), [], set()) == ['go: bisect is absent']
    gaps = root / 'gaps.txt'
    checker.write_gaps(gaps, {('go', 'bisect')}, [])
    written = {'go': checker.names(root, 'go')}
    assert checker.check(checker.absent(all_names, written), [], checker.read_gaps(gaps)) == [
        'go: bisect is there: run --write']
    checker.write_gaps(gaps, set(), [])
    assert not checker.read_gaps(gaps)
    checker.write_gaps(gaps, {('go', 'bisect')}, [])
    assert not checker.read_gaps(gaps), 'gap list grew'
print('language functions: removal detected; stale gaps rejected; gap list cannot grow')
`;
const result = spawnSync('python3', ['-I', '-c', program], { encoding: 'utf8' });
assert.equal(result.status, 0, result.stderr);
process.stdout.write(result.stdout);

// Given a compiled library, detect missing declarations and missing exports in both directions.
const directory = mkdtempSync(join(tmpdir(), 'roots-language-functions-'));
const source = join(directory, 'exports.c');
const library = join(directory, 'exports.so');
writeFileSync(source, 'int rm_roots_bisect(void) { return 0; }\nint rm_roots_extra(void) { return 0; }\n');
const compiled = spawnSync('cc', ['-shared', '-fPIC', source, '-o', library], { encoding: 'utf8' });
assert.equal(compiled.status, 0, compiled.stderr);
const exportTest = String.raw`
import importlib.util
import sys
from pathlib import Path
spec = importlib.util.spec_from_file_location('checker', 'tools/check_language_functions.py')
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)
root = Path(sys.argv[1])
(root / 'capi/include').mkdir(parents=True)
header = root / 'capi/include/ricemath_roots.h'
header.write_text('int rm_roots_bisect(void);\nint rm_roots_absent(void);\n'
                  '/* int rm_roots_comment(void); */\n// int rm_roots_line_comment(void);\n')
assert checker.exports(root, sys.argv[2]) == [
    'rm_roots_absent is in the header and not in the library',
    'rm_roots_extra is in the library and not in the header']
header.write_text('int rm_roots_bisect(void); int rm_roots_extra(void);')
assert checker.exports(root, sys.argv[2]) == []
print('language functions: matching exports pass; undeclared and absent exports rejected')
`;
const checked = spawnSync('python3', ['-I', '-c', exportTest, directory, library], { encoding: 'utf8' });
assert.equal(checked.status, 0, checked.stderr);
process.stdout.write(checked.stdout);
