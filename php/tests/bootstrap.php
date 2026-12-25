<?php

declare(strict_types=1);

// Load the package sources without Composer (the tests run offline).
foreach (['ErrorKind', 'Stop', 'Options', 'Result', 'Bracket', 'Derivatives', 'SystemStop', 'SystemOptions', 'SystemRoot', 'RootsException', 'Roots'] as $name) {
    require_once __DIR__ . '/../src/' . $name . '.php';
}

function check(bool $ok, string $message): void
{
    if (!$ok) {
        fwrite(STDERR, "FAIL: $message\n");
        exit(1);
    }
}
