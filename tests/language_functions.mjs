// Given controlled language sources, exercise the checker without running a solver.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';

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
    assert checker.check(checker.absent(all_names, {'go': set()}), [], set()) == ['go: bisect is absent']
    gaps = root / 'gaps.txt'
    checker.write_gaps(gaps, {('go', 'bisect')}, [])
    assert checker.check(set(), [], checker.read_gaps(gaps)) == ['go: bisect is there: run --write']
    checker.write_gaps(gaps, set(), [])
    assert not checker.read_gaps(gaps)
    checker.write_gaps(gaps, {('go', 'bisect')}, [])
    assert not checker.read_gaps(gaps), 'gap list grew'
print('language functions: removal detected; stale gaps rejected; gap list cannot grow')
`;
const result = spawnSync('python3', ['-I', '-c', program], { encoding: 'utf8' });
assert.equal(result.status, 0, result.stderr);
process.stdout.write(result.stdout);
