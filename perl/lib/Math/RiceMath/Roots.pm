package Math::RiceMath::Roots;
## no critic (Modules::ProhibitMultiplePackages) -- Private records and error classes share the public module to keep the dist within six files.
package Math::RiceMath::Roots::Error;
use strict;
use warnings;
use Carp qw(croak);
## no critic (Subroutines::RequireArgUnpacking, Subroutines::ProhibitBuiltinHomonyms, Modules::ProhibitMultiplePackages) -- Fixed ABI field names and colocated exception classes keep the distribution small.
use overload '""' => 'message', fallback => 1;
sub throw       { my ( $class, %fields ) = @_; croak bless \%fields, $class; }
sub status      { return $_[0]->{status}; }
sub status_name { return $_[0]->{status_name}; }
sub message     { return $_[0]->{message}; }
sub lo          { return $_[0]->{lo}; }
sub hi          { return $_[0]->{hi}; }
sub f_lo        { return $_[0]->{f_lo}; }
sub f_hi        { return $_[0]->{f_hi}; }
sub x           { return $_[0]->{x}; }
sub value       { return $_[0]->{value}; }
sub reason      { return $_[0]->{reason}; }
sub best        { return $_[0]->{best}; }
sub iterations  { return $_[0]->{iterations}; }
sub evaluations { return $_[0]->{evaluations}; }

package Math::RiceMath::Roots::Error::NoSignChange;
use parent -norequire, 'Math::RiceMath::Roots::Error';

package Math::RiceMath::Roots::Error::NonFiniteValue;
use parent -norequire, 'Math::RiceMath::Roots::Error';

package Math::RiceMath::Roots::Error::InvalidInput;
use parent -norequire, 'Math::RiceMath::Roots::Error';

package Math::RiceMath::Roots::Error::IterationLimit;
use parent -norequire, 'Math::RiceMath::Roots::Error';

package Math::RiceMath::Roots::Error::LibraryNotFound;
use parent -norequire, 'Math::RiceMath::Roots::Error';
package Math::RiceMath::Roots::FFI;
use strict;
use warnings;
## no critic (Modules::ProhibitMultiplePackages, Subroutines::RequireArgUnpacking) -- C ABI records are private colocated packages.
use File::Basename qw(dirname);
use File::Spec;
my $extension = $^O eq 'darwin' ? 'dylib' : 'so';
my $root      = dirname( File::Spec->rel2abs(__FILE__) );
for ( 1 .. 4 ) { $root = dirname($root); }
my $fallback
    = File::Spec->catfile( $root, 'target', 'release', "libricemath_roots_capi.$extension" );
my $library = $ENV{RICEMATH_ROOTS_LIB} // $fallback;

if ( !-f $library ) {
    Math::RiceMath::Roots::Error::LibraryNotFound->throw( message =>
            "Math::RiceMath::Roots::Error::LibraryNotFound: RICEMATH_ROOTS_LIB=$library; default=$fallback"
    );
}
require FFI::Platypus;
FFI::Platypus->VERSION('2.00');
require FFI::Platypus::Record;
my $ffi    = FFI::Platypus->new( api => 2, lib => $library );
my $layout = \&FFI::Platypus::Record::record_layout_1;
my @counts = ( uint32 => 'iterations', uint32 => 'evaluations', sint32 => 'stop' );
my @d4     = map { ( 'double', $_ ) } qw(root value lo hi);
my @f4     = map { ( 'float',  $_ ) } qw(root value lo hi);
my @d6     = map { ( 'double', $_ ) } qw(x value lo hi f_lo f_hi);
my @f6     = map { ( 'float',  $_ ) } qw(x value lo hi f_lo f_hi);
{

    package Math::RiceMath::Roots::FFI::Options;
    $layout->( double => 'xtol', double => 'rtol', uint32 => 'max_iter' );

    package Math::RiceMath::Roots::FFI::Options32;
    $layout->( float => 'xtol', float => 'rtol', uint32 => 'max_iter' );

    package Math::RiceMath::Roots::FFI::Result;
    $layout->( @d4, @counts );

    package Math::RiceMath::Roots::FFI::Result32;
    $layout->( @f4, @counts );

    package Math::RiceMath::Roots::FFI::Detail;
    $layout->( sint32 => 'status', @d6, 'string(64)' => 'reason' );

    package Math::RiceMath::Roots::FFI::Detail32;
    $layout->( sint32 => 'status', @f6, 'string(64)' => 'reason' );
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
package Math::RiceMath::Roots;
use strict;
use warnings;
use Exporter     qw(import);
use Scalar::Util qw(looks_like_number);
use POSIX        qw(nan);
use Carp         qw(croak);
## no critic (ErrorHandling::RequireCarping) -- Callback rethrows must preserve exceptions unchanged.
## no critic (Subroutines::RequireArgUnpacking) -- Forwarding wrappers and record accessors preserve argument lists.
our @EXPORT_OK = qw(default_options default_options_f32 bisect bisect_f32);
our $VERSION   = '0.1.0';
my $native = Math::RiceMath::Roots::FFI::version();
croak "C library version $native differs from distribution $VERSION\n" if $native ne $VERSION;
$VERSION = $native;

sub _options {
    my ($suffix) = @_;
    my $width    = $suffix ? '32' : q{};
    my $options  = "Math::RiceMath::Roots::FFI::Options$width"->new;
    Math::RiceMath::Roots::FFI->can("defaults$suffix")->($options);
    return $options;
}
sub default_options     { return _defaults(q{}); }
sub default_options_f32 { return _defaults('_f32'); }

sub _defaults {
    my $options = _options( $_[0] );
    return { map { $_ => $options->$_() } qw(xtol rtol max_iter) };
}
sub bisect     { return _bisect( q{},    @_ ); }
sub bisect_f32 { return _bisect( '_f32', @_ ); }

sub _bisect {
    my ( $suffix, $f, $a, $b, %opt ) = @_;
    my $options = _options($suffix);
    for my $key ( keys %opt ) {
        croak "Unknown option: $key\n" if $key !~ /\A(?:xtol|rtol|max_iter)\z/x;
        $options->$key( $opt{$key} );
    }
    my $width  = $suffix ? '32' : q{};
    my $out    = "Math::RiceMath::Roots::FFI::Result$width"->new;
    my $detail = "Math::RiceMath::Roots::FFI::Detail$width"->new;
    my ( $exception, $failed );
    my $callback = Math::RiceMath::Roots::FFI::closure(
        sub {
            my ($x) = @_;
            my $value;
            my $ok = eval {
                $value = $f->($x);
                croak "Callback returned a non-numeric value\n" if !looks_like_number($value);
                1;
            };
            if ( !$ok ) { ( $exception, $failed ) = ( $@, 1 ) if !$failed; return nan(0); }
            return $value;
        }
    );
    my $status = Math::RiceMath::Roots::FFI->can("solve$suffix")
        ->( $callback, undef, $a, $b, $options, $out, $detail );
    die $exception if $failed;
    if ($status) {
        my @classes = qw(NoSignChange NonFiniteValue InvalidInput IterationLimit);
        my $class   = 'Math::RiceMath::Roots::Error';
        $class .= "::$classes[$status - 1]" if $status <= 4;
        my $name   = Math::RiceMath::Roots::FFI::status_name($status);
        my %fields = map { $_ => $detail->$_() } qw(x value lo hi f_lo f_hi reason);
        $fields{reason} =~ s/\x00.*\z//sx;
        @fields{qw(best iterations evaluations)}
            = ( $out->root, $out->iterations, $out->evaluations )
            if $status == 4;
        $class->throw( %fields, status => $status, status_name => $name, message => $name );
    }
    my %result = map { $_ => $out->$_() } qw(root value lo hi iterations evaluations);
    $result{stop} = (qw(none exact_zero tolerance no_progress))[ $out->stop ];
    return \%result;
}
1;

=head1 NAME

Math::RiceMath::Roots - Bisection over the RiceMath C library

=head1 SYNOPSIS

 use Math::RiceMath::Roots qw(bisect);
 my $root = bisect(sub { $_[0] ** 3 - 2 * $_[0] - 5 }, 2, 3);

=head1 DESCRIPTION

Requires FFI::Platypus 2.x; set C<RICEMATH_ROOTS_LIB> or build the release library.

=head2 default_options / default_options_f32

Return fresh hashes containing C<xtol>, C<rtol>, C<max_iter> for each precision.

=head2 bisect / bisect_f32

C<bisect($f, $a, $b, %opt)> returns C<root>, C<value>, C<lo>, C<hi>, C<iterations>,
C<evaluations>, C<stop> (C<exact_zero>, C<tolerance>, C<no_progress>) in a hash ref.
The f32 variant rounds inputs and outputs to float.

=head1 ERRORS

Throws L<Math::RiceMath::Roots::Error> subclasses with C status and detail accessors.
Non-numeric callbacks throw a message; callback exceptions retain identity.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
