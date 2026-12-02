package Math::RiceMath::Roots::FFI;
use strict;
use warnings;
## no critic (Modules::ProhibitMultiplePackages, Subroutines::RequireArgUnpacking) -- C ABI records are private colocated packages.
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::Roots::Error;

my $extension = $^O eq 'darwin' ? 'dylib' : 'so';
my $fallback  = File::Spec->rel2abs(
    File::Spec->catfile(
        dirname(__FILE__), ('..') x 5,
        'target', 'release', "libricemath_roots_capi.$extension"
    )
);
my $library = $ENV{RICEMATH_ROOTS_LIB} // $fallback;

if ( !-f $library ) {
    Math::RiceMath::Roots::Error::LibraryNotFound->throw( message =>
            "Math::RiceMath::Roots::Error::LibraryNotFound: RICEMATH_ROOTS_LIB=$library; default=$fallback"
    );
}
require FFI::Platypus;
FFI::Platypus->VERSION('2.00');
require FFI::Platypus::Record;
my $ffi = FFI::Platypus->new( api => 2, lib => $library );
{

    package Math::RiceMath::Roots::FFI::Options;
    FFI::Platypus::Record::record_layout_1(
        double => 'xtol',
        double => 'rtol',
        uint32 => 'max_iter'
    );

    package Math::RiceMath::Roots::FFI::Options32;
    FFI::Platypus::Record::record_layout_1(
        float  => 'xtol',
        float  => 'rtol',
        uint32 => 'max_iter'
    );

    package Math::RiceMath::Roots::FFI::Result;
    FFI::Platypus::Record::record_layout_1(
        ( map { ( 'double', $_ ) } qw(root value lo hi) ),
        uint32 => 'iterations',
        uint32 => 'evaluations',
        sint32 => 'stop'
    );

    package Math::RiceMath::Roots::FFI::Result32;
    FFI::Platypus::Record::record_layout_1(
        ( map { ( 'float', $_ ) } qw(root value lo hi) ),
        uint32 => 'iterations',
        uint32 => 'evaluations',
        sint32 => 'stop'
    );

    package Math::RiceMath::Roots::FFI::Detail;
    FFI::Platypus::Record::record_layout_1(
        sint32 => 'status',
        ( map { ( 'double', $_ ) } qw(x value lo hi f_lo f_hi) ), 'string(64)' => 'reason'
    );

    package Math::RiceMath::Roots::FFI::Detail32;
    FFI::Platypus::Record::record_layout_1(
        sint32 => 'status',
        ( map { ( 'float', $_ ) } qw(x value lo hi f_lo f_hi) ), 'string(64)' => 'reason'
    );
}
for my $suffix ( '', '_f32' ) {
    my $width  = $suffix ? '32'    : q{};
    my $number = $suffix ? 'float' : 'double';
    for my $record (qw(Options Result Detail)) {
        $ffi->type( "record(Math::RiceMath::Roots::FFI::$record$width)*" => "$record$suffix" );
    }
    $ffi->type( "($number,opaque)->$number" => "Callback$suffix" );
    $ffi->attach( [ "rm_roots_options_default$suffix" => "defaults$suffix" ],
        ["Options$suffix"] => 'sint32' );
    $ffi->attach(
        [ "rm_roots_bisect_detail$suffix" => "solve$suffix" ],
        [   "Callback$suffix", 'opaque',        $number, $number,
            "Options$suffix",  "Result$suffix", "Detail$suffix"
        ] => 'sint32'
    );
}
$ffi->attach( [ rm_roots_status_name => 'status_name' ], ['sint32'] => 'string' );
$ffi->attach( [ rm_roots_version     => 'version' ],     []         => 'string' );
sub closure { return $ffi->closure( $_[0] ); }
1;

=head1 NAME

Math::RiceMath::Roots::FFI - Internal C ABI records and loader

=head1 DESCRIPTION

Loads C<RICEMATH_ROOTS_LIB>, or the repository release library. Owns the
FFI::Platypus instance, C ABI records and callback closures. Internal API.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
