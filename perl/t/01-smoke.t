package main;
use strict;
use warnings;
use Carp qw(croak);
use if !$^C, 'Test2::V0';
## no critic (Modules::ProhibitConditionalUseStatements) -- Syntax checks run without optional test dependencies.
use File::Temp qw(tempdir tempfile);
use version;
## no critic (ErrorHandling::RequireCheckingReturnValueOfEval, Subroutines::ProtectPrivateSubs) -- Discovery tests exercise private helpers without loading native code.
my $loaded = eval { require Math::RiceMath::Roots; 1; };
my $error  = $@;
ok( version::is_strict($Math::RiceMath::Roots::VERSION), 'strict CPAN version' );
is( $Math::RiceMath::Roots::VERSION, 'v0.1.1', 'release version' );
my $names = Math::RiceMath::Roots::FFI->can('_library_names');
ok( $names, 'platform filename helper exists' );

if ($names) {
    is( [ $names->('MSWin32') ],
        [qw(ricemath_roots_capi.dll libricemath_roots_capi.dll)],
        'Windows names'
    );
    is( [ $names->('darwin') ], ['libricemath_roots_capi.dylib'], 'macOS name' );
    is( [ $names->('linux') ],  ['libricemath_roots_capi.so'],    'Linux name' );
    my $dir = tempdir( CLEANUP => 1 );
    local $ENV{RICEMATH_ROOTS_LIB} = "$dir/missing";
    eval { Math::RiceMath::Roots::FFI::_find_library(); };
    isa_ok( $@, ['Math::RiceMath::Roots::Error::LibraryNotFound'] );
    my $failure = "$@";
    like( $failure, qr/RICEMATH_ROOTS_LIB/x,     'override named' );
    like( $failure, qr/libricemath_roots_capi/x, 'platform name' );
    my $releases = 'https://github.com/ricemath/ricemath-roots/releases';
    like( $failure, qr/\Q$releases\E/x, 'prebuilt archive URL' );
    my ( $handle, $path ) = tempfile( DIR => $dir );
    close $handle or croak $!;
    local $ENV{RICEMATH_ROOTS_LIB} = $path;
    is( Math::RiceMath::Roots::FFI::_find_library(), $path, 'explicit file wins' );
}
SKIP: {
    if ( !$loaded ) {
        croak $error if $ENV{RICEMATH_ROOTS_LIB} || "$error" !~ /LibraryNotFound/x;
        diag("Native library unavailable: $error");
        skip 'native library is not installed', 3;
    }
    ok( Math::RiceMath::Roots::default_options()->{max_iter} > 0, 'default options' );
    for my $method (qw(bisect brent)) {
        my $r = Math::RiceMath::Roots->can($method)->( sub { return $_[0]; }, 0, 1 );
        is( $r->{root}, 0, "$method endpoint root" );
    }
}
done_testing();
1;
