<?php

declare(strict_types=1);

// Given each function of the C header, when this test runs, then PHP calls it or the page names a reason.
require __DIR__ . '/bootstrap.php';

use RiceMath\Roots\Roots;

$headerPath = getenv('RICEMATH_ROOTS_HEADER') ?: __DIR__ . '/../../capi/include/ricemath_roots.h';
$tablePath = getenv('RICEMATH_ROOTS_COVERAGE_TABLE') ?: __DIR__ . '/../../docs/language-coverage.md';
$header = file_get_contents($headerPath);
preg_match_all('/^(?:int32_t|const char \*)\s*(rm_roots_\w+)\(/m', (string) $header, $m);
$declared = array_values(array_unique($m[1]));
sort($declared);
<<<<<<< HEAD
check(count($declared) === 52, 'header function count is ' . count($declared));
=======
check(count($declared) > 0, 'no function found in the header');
preg_match_all('/^\|\s*PHP\s*\|\s*`?(rm_roots_\w+)`?\s*\|/m', (string) file_get_contents($tablePath), $t);
$tabled = $t[1];
>>>>>>> c8a046fde3c07ce05ca4fb894a18274af549bfa9

$called = Roots::nativeFunctions();

$named = 0;
foreach ($declared as $name) {
    if (in_array($name, $called, true)) {
        continue;
    }
    check(in_array($name, $tabled, true), "$name has no call and no line in docs/language-coverage.md");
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
echo 'PHP coverage: ' . count($called) . ' header functions called, ' . $named . " in the table\n";
