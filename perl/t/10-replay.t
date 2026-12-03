package main;
use strict;
use warnings;
use if !$^C, 'Test2::V0';
## no critic (Modules::ProhibitConditionalUseStatements) -- Syntax checks run without optional test dependencies.
require Math::RiceMath::Roots;
ok( Math::RiceMath::Roots->can('_run_native'), 'native callback runner exists' );
done_testing();
1;
