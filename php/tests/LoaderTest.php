<?php

declare(strict_types=1);

// Given each place the loader looks, when the library is there or not, then the package loads it
// in the documented order, or throws a Library error that tells about ffi.enable.
require __DIR__ . '/bootstrap.php';

$lib = getenv('RICEMATH_ROOTS_LIB');
check(is_string($lib) && is_file($lib), 'RICEMATH_ROOTS_LIB must name the library');
$file = basename($lib);

/** Run a child PHP process that loads the package at $src and prints the C version. */
function child(string $src, array $env): array
{
    $code = 'require "' . $src . '/bootstrap.php"; try { echo RiceMath\Roots\Roots::version(); }'
        . ' catch (RiceMath\Roots\RootsException $e) { echo "ERR:", $e->kind->name, ":", $e->reason; }';
    $process = proc_open(
        [PHP_BINARY, '-d', 'ffi.enable=1', '-r', $code],
        [1 => ['pipe', 'w'], 2 => ['pipe', 'w']],
        $pipes,
        null,
        $env + ['PATH' => (string) getenv('PATH')],
    );
    $out = (string) stream_get_contents($pipes[1]);
    $err = (string) stream_get_contents($pipes[2]);
    proc_close($process);
    return [$out, $err];
}

$root = sys_get_temp_dir() . '/ricemath-php-loader-' . getmypid();
mkdir($root . '/pkg/src', 0o700, true);
mkdir($root . '/pkg/tests', 0o700, true);
mkdir($root . '/pkg/lib', 0o700, true);
mkdir($root . '/sys', 0o700, true);
foreach (glob(__DIR__ . '/../src/*.php') as $f) {
    copy($f, $root . '/pkg/src/' . basename($f));
}
copy(__DIR__ . '/bootstrap.php', $root . '/pkg/tests/bootstrap.php');
$tests = $root . '/pkg/tests';

// 1. The environment variable.
[$out] = child($tests, ['RICEMATH_ROOTS_LIB' => $lib]);
check($out !== '' && !str_starts_with($out, 'ERR'), "environment variable: $out");
$version = $out;

// 2. A wrong path and no other library: a Library error that says how to enable FFI.
[$out] = child($tests, ['RICEMATH_ROOTS_LIB' => $root . '/none.so']);
check(str_starts_with($out, 'ERR:Library:') && str_contains($out, 'ffi.enable') && str_contains($out, 'none.so'), "wrong path: $out");

// 3. The library in the package (lib/ next to src/).
copy($lib, $root . '/pkg/lib/' . $file);
[$out] = child($tests, []);
check($out === $version, "package library: $out");
check(str_starts_with(child($tests, ['RICEMATH_ROOTS_LIB' => $root . '/none.so'])[0], $version), 'a bad variable falls back to the package');
unlink($root . '/pkg/lib/' . $file);

// 4. The system search (here the library path of the loader).
if (PHP_OS_FAMILY === 'Linux') {
    copy($lib, $root . '/sys/' . $file);
    [$out] = child($tests, ['LD_LIBRARY_PATH' => $root . '/sys']);
    check($out === $version, "system search: $out");
    unlink($root . '/sys/' . $file);
}

// 5. Nothing found.
[$out] = child($tests, []);
check(str_starts_with($out, 'ERR:Library:'), "no library: $out");

foreach (glob($root . '/pkg/src/*') as $f) {
    unlink($f);
}
unlink($root . '/pkg/tests/bootstrap.php');
foreach (['/pkg/src', '/pkg/tests', '/pkg/lib', '/pkg', '/sys', ''] as $d) {
    rmdir($root . $d);
}
echo "PHP loader: environment variable, package folder, system search and the error text behave as documented\n";
