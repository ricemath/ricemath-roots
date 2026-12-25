<?php

declare(strict_types=1);

// Given the page, when the examples run, then each output is equal to the page.
require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(__DIR__ . '/../README.md');
$count = preg_match_all('/```php\n(<\?php\n(?:(?!```).)*)```\s*\nOutput:\s*\n\s*```text\n(.*?)```/s', $page, $blocks, PREG_SET_ORDER);
check($count === 2, "expected 2 runnable examples, found $count");

$dir = sys_get_temp_dir() . '/ricemath-php-doc-' . getmypid();
mkdir($dir . '/vendor', 0o700, true);
file_put_contents($dir . '/vendor/autoload.php', "<?php\nrequire " . var_export(__DIR__ . '/bootstrap.php', true) . ";\n");
foreach ($blocks as $i => [, $code, $expected]) {
    $file = $dir . "/example$i.php";
    file_put_contents($file, $code);
    $process = proc_open(
        [PHP_BINARY, '-d', 'ffi.enable=1', $file],
        [1 => ['pipe', 'w'], 2 => ['pipe', 'w']],
        $pipes,
        $dir,
        ['RICEMATH_ROOTS_LIB' => (string) getenv('RICEMATH_ROOTS_LIB'), 'PATH' => (string) getenv('PATH')],
    );
    $out = (string) stream_get_contents($pipes[1]);
    $err = (string) stream_get_contents($pipes[2]);
    $status = proc_close($process);
    unlink($file);
    check($status === 0 && $err === '' && $out === $expected, "example $i printed: $out$err");
}
unlink($dir . '/vendor/autoload.php');
rmdir($dir . '/vendor');
rmdir($dir);
echo "PHP user page: both examples run and print the documented output\n";
