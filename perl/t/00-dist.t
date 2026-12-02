package main;
use strict;
use warnings;
use Carp qw(croak);

use if !$^C, 'Test2::V0';
## no critic (Modules::ProhibitConditionalUseStatements) -- Syntax checks run without optional test dependencies.
use File::Find qw(find);
use Cwd        qw(abs_path);
use IPC::Open3 qw(open3);
use Symbol     qw(gensym);
require Math::RiceMath::Roots;
open my $manifest, '<', 'perl/MANIFEST' or croak $!;
my @listed = <$manifest>;
chomp @listed;
my %listed = map { $_ => 1 } @listed;
close $manifest or croak $!;
find(
    sub {
        return if !-f;
        ( my $name = $File::Find::name ) =~ s{\Aperl/}{}x;
        ok( $listed{$name}, "$name in MANIFEST" );
    },
    'perl'
);
for my $name ( sort keys %listed ) { ok( -f "perl/$name", "$name exists" ); }
open my $cargo, '<', 'Cargo.toml' or croak $!;
my ($version) = map { /\Aversion \s* = \s* "([^"]+)"/x ? $1 : () } <$cargo>;
close $cargo or croak $!;
is( $Math::RiceMath::Roots::VERSION, $version, 'C and distribution match Cargo version' );
{
    local $ENV{RICEMATH_ROOTS_LIB} = abs_path('perl') . '/missing-library';
    my $err = gensym;
    my $pid = open3( undef, my $out, $err, $^X, '-Iperl/lib', '-e',
        'eval { require Math::RiceMath::Roots }; my $e = $@; print ref($e), q(:), $e; exit($e ? 1 : 0)'
    );
    my $text = do { local $/ = undef; <$out> };
    waitpid $pid, 0;
    isnt( $?, 0, 'missing library fails' );
    like( $text, qr/Math::RiceMath::Roots::Error::LibraryNotFound/x, 'typed loader error' );
    like( $text, qr/missing-library.*target\/release/sx,             'both locations named' );
}
done_testing();
1;
