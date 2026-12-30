<?php

declare(strict_types=1);

// Given the Install section of php/README.md, when its Composer block is read, then it is a path
// repository that points at this php folder, requires ricemath/roots, and names no registry install.
require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(__DIR__ . '/../README.md');
$start = strpos($page, "\n## Install\n");
check($start !== false, 'php/README.md has no ## Install section');
$section = substr($page, $start, (int) strpos($page, "\n## ", $start + 1) - $start);
check(
    preg_match('/```json\n(.*?)```/s', $section, $m) === 1,
    'Install section has no JSON Composer block',
);
$composer = json_decode($m[1], true, 512, JSON_THROW_ON_ERROR);
$repo = $composer['repositories'][0] ?? null;
check(is_array($repo) && ($repo['type'] ?? '') === 'path', 'first repository is not a path repository');
check(
    str_ends_with(rtrim((string) ($repo['url'] ?? ''), '/'), '/php'),
    'path repository url does not end in /php',
);
check(isset($composer['require']['ricemath/roots']), 'Install block does not require ricemath/roots');
check(!str_contains($section, 'composer require ricemath/'), 'Install section names a registry install');
check(str_contains($section, 'ffi.enable'), 'Install section lost the ffi.enable text');
check(str_contains($section, 'RICEMATH_ROOTS_LIB'), 'Install section lost the loader order text');
echo "PHP install lines: path repository to php/, require ricemath/roots, no registry install\n";
