package main;
use strict;
use warnings;
## no critic (ErrorHandling::RequireCheckingReturnValueOfEval, ErrorHandling::RequireCarping) -- Exception tests inspect the saved error directly.
use Carp qw(croak);

use if !$^C, 'Test2::V0';
## no critic (Modules::ProhibitConditionalUseStatements) -- Syntax checks run without optional test dependencies.
use POSIX qw(nan);
require Math::RiceMath::Roots;
my $cubic = sub { my ($x) = @_; return $x * $x * $x - 2 * $x - 5; };
for my $suffix ( '', '_f32' ) {
    my $solve  = Math::RiceMath::Roots->can("bisect$suffix");
    my $result = $solve->( $cubic, 2, 3 );

    # Bits captured from scalar Rust bisect through the C ABI; f32 callbacks
    # evaluate in f64 and round once, matching this Perl callback.
    my @bits
        = $suffix
        ? qw(40060d20 b693fa32 40060d20 40060d24)
        : qw(4000c1a435082000 3da10e0000000000 4000c1a435081000 4000c1a435082000);
    my $pack = $suffix ? 'f>' : 'd>';
    is( [ map { unpack 'H*', pack $pack, $result->{$_} } qw(root value lo hi) ],
        \@bits, "scalar Rust bits $suffix" );
    is( [ @{$result}{qw(iterations evaluations stop)} ],
        [ $suffix ? ( 20, 22 ) : ( 39, 41 ), 'tolerance' ],
        "counts and stop $suffix"
    );
    my @cases = (
        [   sub { $_[0] * $_[0] + 1 },
            -1, 1, {}, 'NoSignChange', { lo => -1, hi => 1, f_lo => 2, f_hi => 2 }
        ],
        [   $cubic, 2, 3, { max_iter => 0 },
            'InvalidInput', { reason => 'max_iter must be at least 1' }
        ],
        [ $cubic,                 nan(0), 3, {}, 'InvalidInput',   {} ],
        [ sub { return nan(0); }, 2,      3, {}, 'NonFiniteValue', { x => 2 } ],
        [   $cubic, 2, 3, { max_iter => 1 },
            'IterationLimit', { best => 2, lo => 2, hi => 2.5, iterations => 1, evaluations => 3 }
        ],
    );

    for my $case (@cases) {
        my ( $f, $a, $b, $opt, $class, $fields ) = @{$case};
        eval { $solve->( $f, $a, $b, %{$opt} ); };
        my $error = $@;
        isa_ok( $error, ["Math::RiceMath::Roots::Error::$class"] );
        for my $key ( sort keys %{$fields} ) { is( $error->$key(), $fields->{$key}, $key ); }
        ok( $error->status > 0 && length $error->status_name, 'status metadata' );
        is( "$error", $error->message, 'stringifies to message' );
        if ( $class eq 'NonFiniteValue' ) { ok( $error->value != $error->value, 'NaN detail' ); }
    }
    my $message = "callback failed\n";
    eval {
        $solve->( sub { die $message; }, 2, 3 );
    };
    is( $@, $message, 'callback string preserved' );
    my $exception = bless {}, 'Local::Exception';
    eval {
        $solve->( sub { die $exception; }, 2, 3 );
    };
    is( $@, $exception, 'callback exception preserved' );
    eval {
        $solve->( sub { return 'not numeric'; }, 2, 3 );
    };
    like( $@, qr/non-numeric/x, 'non-numeric callback rejected' );
    is( $solve->( sub { return $_[0]; }, 0, 1 )->{stop}, 'exact_zero', 'endpoint zero' );
}
done_testing();
1;
