use strict;
use warnings;
require Test2::V0;
Test2::V0->import;
use File::Find qw(find);
use Cwd        qw(abs_path);
use IPC::Open3 qw(open3);
use Symbol     qw(gensym);

require Math::RiceMath::Roots;
open my $manifest, '<', 'perl/MANIFEST' or die $!;
my %listed = map { chomp; $_ => 1 } <$manifest>;
close $manifest or die $!;
find(
    sub {
        return if !-f;
        ( my $name = $File::Find::name ) =~ s{\Aperl/}{};
        ok( $listed{$name}, "$name in MANIFEST" );
    },
    'perl'
);
for my $name ( sort keys %listed ) { ok( -f "perl/$name", "$name exists" ); }
open my $cargo, '<', 'Cargo.toml' or die $!;
my ($version) = map { /\Aversion = "([^"]+)"/ ? $1 : () } <$cargo>;
close $cargo or die $!;
is( $Math::RiceMath::Roots::VERSION, $version, 'C and distribution match Cargo version' );
{
    local $ENV{RICEMATH_ROOTS_LIB} = abs_path('perl') . '/missing-library';
    my $err = gensym;
    my $pid = open3( undef, my $out, $err, $^X, '-Iperl/lib', '-e',
        'eval { require Math::RiceMath::Roots }; print ref($@), q(:), $@; exit(!$@)' );
    my $text = do { local $/; <$out> };
    waitpid $pid, 0;
    isnt( $?, 0, 'missing library fails' );
    like( $text, qr/Math::RiceMath::Roots::Error::LibraryNotFound/, 'typed loader error' );
    like( $text, qr/missing-library.*target\/release/s,             'both locations named' );
}
done_testing();
