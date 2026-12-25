<?php

declare(strict_types=1);

// Given each function of the C header, when this test runs, then PHP calls it or the page names a reason.
require __DIR__ . '/bootstrap.php';

use RiceMath\Roots\Roots;

$header = file_get_contents(__DIR__ . '/../../capi/include/ricemath_roots.h');
preg_match_all('/^(?:int32_t|const char \*)\s*(rm_roots_\w+)\(/m', (string) $header, $m);
$declared = array_values(array_unique($m[1]));
sort($declared);
check(count($declared) === 47, 'header function count is ' . count($declared));

$called = Roots::nativeFunctions();
$page = (string) file_get_contents(__DIR__ . '/../README.md');
$section = explode('## C header coverage', $page)[1] ?? '';
check($section !== '', 'the page has no C header coverage section');

$named = 0;
foreach ($declared as $name) {
    if (in_array($name, $called, true)) {
        continue;
    }
    check(str_contains($section, '`' . $name . '`'), "$name has no call and no reason on the page");
    $named++;
}
foreach ($called as $name) {
    check(in_array($name, $declared, true), "$name is called but not in the header");
}
// Every PHP method named in the table of calls exists.
foreach (['optionsDefault', 'optionsDefaultF32', 'statusName', 'version', 'expandBracket', 'expandBracketF32'] as $method) {
    check(method_exists(Roots::class, $method), "method $method is missing");
}
foreach (['bisect', 'brent', 'toms748', 'chandrupatla', 'itp', 'ridders', 'newton', 'halley'] as $method) {
    check(method_exists(Roots::class, $method) && method_exists(Roots::class, $method . 'F32'), "method $method is missing");
}
echo 'PHP coverage: ' . count($called) . ' header functions called, ' . $named . " named on the page\n";
