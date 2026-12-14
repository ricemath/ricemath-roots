package Math::RiceMath::Roots;
use strict;
use warnings;
our $VERSION = 'v0.1.1';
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

sub _library_names {
    my ($platform) = @_;
    return qw(ricemath_roots_capi.dll libricemath_roots_capi.dll) if $platform eq 'MSWin32';
    return 'libricemath_roots_capi.dylib'                         if $platform eq 'darwin';
    return 'libricemath_roots_capi.so';
}

sub _first_file {
    my (@paths) = @_;
    for my $path (@paths) { return $path if defined $path && -f $path; }
    return;
}

sub _in_dirs {
    my ( $names, @dirs ) = @_;
    for my $dir (@dirs) {
        next if !defined $dir || ref $dir || !length $dir;
        my $found = _first_file( map { File::Spec->catfile( $dir, $_ ) } @{$names} );
        return $found if defined $found;
    }
    return;
}

sub _not_found {
    my ( $names, $detail ) = @_;
    Math::RiceMath::Roots::Error::LibraryNotFound->throw(
              message => 'Math::RiceMath::Roots::Error::LibraryNotFound: RICEMATH_ROOTS_LIB '
            . $detail
            . '; need '
            . join( ', ', @{$names} )
            . '; get https://github.com/ricemath/ricemath-roots/releases' );
    return;
}

sub _find_library {
    my @names    = _library_names($^O);
    my $override = $ENV{RICEMATH_ROOTS_LIB};
    if ( defined $override && length $override ) {
        return $override if -f $override;
        return _not_found( \@names, "does not exist: $override" );
    }

    # Optional providers do not add required CPAN dependencies.
    my $alien = eval {
        require Alien::RiceMath;
        my $files
            = Alien::RiceMath->can('dynamic_libs')
            ? _first_file( Alien::RiceMath->dynamic_libs )
            : undef;
        $files // _in_dirs( \@names, Alien::RiceMath->dist_dir,
            File::Spec->catdir( Alien::RiceMath->dist_dir, 'lib' ) );
    };
    return $alien if defined $alien;
    my $share = _in_dirs( \@names,
        map { File::Spec->catdir( $_, qw(auto share dist Math-RiceMath-Roots) ) }
        grep { !ref $_ } @INC );
    return $share if defined $share;
    my $checked = eval {
        require FFI::CheckLib;
        _first_file( FFI::CheckLib::find_lib( lib => 'ricemath_roots_capi' ) );
    };
    return $checked if defined $checked;
    my $variable
        = $^O eq 'MSWin32' ? 'PATH' : $^O eq 'darwin' ? 'DYLD_LIBRARY_PATH' : 'LD_LIBRARY_PATH';
    my $separator = $^O eq 'MSWin32' ? qr/;/x : qr/:/x;
    my $system    = _in_dirs(
        \@names,
        split( $separator, $ENV{$variable} // q{} ),
        qw(/usr/local/lib /usr/lib /opt/homebrew/lib)
    );
    return $system if defined $system;
    my $root = dirname( File::Spec->rel2abs(__FILE__) );
    for ( 1 .. 4 ) { $root = dirname($root); }
    my $fallback = _in_dirs( \@names, File::Spec->catdir( $root, 'target', 'release' ) );
    return $fallback if defined $fallback;
    return _not_found( \@names, 'is unset or empty' );
}
my $library = _find_library();
require FFI::Platypus;
FFI::Platypus->VERSION('2.00');
require FFI::Platypus::Record;
require FFI::Platypus::Buffer;
require FFI::Platypus::Memory;
FFI::Platypus::Buffer->import('scalar_to_buffer');
FFI::Platypus::Memory->import('memcpy');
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

    package Math::RiceMath::Roots::FFI::Bracket;
    $layout->( ( map { ( double => $_ ) } qw(lo hi f_lo f_hi) ), uint32 => 'evaluations' );

    package Math::RiceMath::Roots::FFI::Bracket32;
    $layout->( ( map { ( float => $_ ) } qw(lo hi f_lo f_hi) ), uint32 => 'evaluations' );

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
    $ffi->type( "($number,opaque)->$number"                          => "Callback$suffix" );
    $ffi->type( "($number,opaque,opaque,opaque)->void"               => "CallbackD1$suffix" );
    $ffi->type( "($number,opaque,opaque,opaque,opaque)->void"        => "CallbackD2$suffix" );
    $ffi->type( "record(Math::RiceMath::Roots::FFI::Bracket$width)*" => "Bracket$suffix" );
    $ffi->attach( [ "rm_roots_options_default$suffix" => "defaults$suffix" ],
        ["Options$suffix"] => 'sint32' );
    my @tail  = ( "Options$suffix", "Result$suffix", "Detail$suffix" );
    my %shape = ( f => [ "Callback$suffix", 'opaque', $number, $number ] );
    $shape{d1} = [ "CallbackD1$suffix", 'opaque', $number, $number, $number ];
    $shape{d2} = [ "CallbackD2$suffix", 'opaque', $number, $number, $number ];
    my %kind = map { $_ => 'f' } qw(bisect brent toms748 chandrupatla itp ridders);
    @kind{qw(newton halley)} = qw(d1 d2);

    for my $name ( sort keys %kind ) {
        $ffi->attach(
            [ "rm_roots_${name}_detail$suffix" => "solve_$name$suffix" ],
            [ @{ $shape{ $kind{$name} } }, @tail ] => 'sint32'
        );
    }
    $ffi->attach(
        [ "rm_roots_expand_bracket_detail$suffix" => "solve_expand_bracket$suffix" ],
        [   "Callback$suffix", 'opaque', $number,          $number,
            $number,           'uint32', "Bracket$suffix", "Detail$suffix"
        ] => 'sint32'
    );
}
$ffi->attach( [ rm_roots_status_name => 'status_name' ], ['sint32'] => 'string' );
$ffi->attach( [ rm_roots_version     => 'version' ],     []         => 'string' );
sub closure { return $ffi->closure( $_[0] ); }

sub store {
    my ( $ptr, $format, $value ) = @_;
    my $buf = pack $format, $value;
    my ( $src, $size ) = scalar_to_buffer($buf);
    memcpy( $ptr, $src, $size );
    return;
}

package Math::RiceMath::Roots;
use strict;
use warnings;
use Exporter     qw(import);
use Scalar::Util qw(looks_like_number);
use POSIX        qw(nan);
use Carp         qw(croak);
## no critic (ErrorHandling::RequireCarping) -- Callback rethrows must preserve exceptions unchanged.
## no critic (Subroutines::RequireArgUnpacking) -- Forwarding wrappers and record accessors preserve argument lists.
our @EXPORT_OK = qw(default_options default_options_f32 bisect bisect_f32 brent brent_f32
    toms748 toms748_f32 chandrupatla chandrupatla_f32 itp itp_f32 ridders ridders_f32
    newton newton_f32 halley halley_f32 expand_bracket expand_bracket_f32);
my $native = Math::RiceMath::Roots::FFI::version();
croak "C library version $native differs from distribution $VERSION\n" if "v$native" ne $VERSION;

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
my %shapes = ( f => 1, d1 => 2, d2 => 3 );
for my $name (qw(bisect brent toms748 chandrupatla itp ridders newton halley)) {
    for my $suffix ( q{}, '_f32' ) {
        my $shape = $name eq 'newton' ? 'd1' : $name eq 'halley' ? 'd2' : 'f';
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Installs the public wrappers.
        *{"$name$suffix"} = sub { return _solve( $suffix, $name, $shape, @_ ); };
    }
}
sub expand_bracket     { return _expand( q{},    @_ ); }
sub expand_bracket_f32 { return _expand( '_f32', @_ ); }

sub _setup {
    my ( $suffix, $opt ) = @_;
    my $options = _options($suffix);
    for my $key ( keys %{$opt} ) {
        croak "Unknown option: $key\n" if $key !~ /\A(?:xtol|rtol|max_iter)\z/x;
        $options->$key( $opt->{$key} );
    }
    return $options;
}

sub _callback {
    my ( $suffix, $shape, $f, $state ) = @_;
    my $count  = $shapes{$shape};
    my $format = $suffix ? 'f' : 'd';
    return Math::RiceMath::Roots::FFI::closure(
        sub {
            my ( $x, undef, @ptr ) = @_;
            my @v;
            my $ok = eval {
                @v = $f->($x);
                croak "Callback returned " . scalar(@v) . " values; expected $count\n"
                    if @v < $count;
                croak "Callback returned a non-numeric value\n"
                    if grep { !looks_like_number($_) } @v[ 0 .. $count - 1 ];
                1;
            };
            if ( !$ok ) {
                ( $state->{exception}, $state->{failed} ) = ( $@, 1 ) if !$state->{failed};
                @v = ( nan(0) ) x $count;
            }
            return $v[0] if !@ptr;
            Math::RiceMath::Roots::FFI::store( $ptr[$_], $format, $v[$_] ) for 0 .. $#ptr;
            return;
        }
    );
}

sub _finish {
    my ( $status, $state, $detail, $best ) = @_;
    die $state->{exception} if $state->{failed};
    return                  if !$status;
    my @classes = qw(NoSignChange NonFiniteValue InvalidInput IterationLimit);
    my $class   = 'Math::RiceMath::Roots::Error';
    $class .= "::$classes[$status - 1]" if $status <= 4;
    my %fields = map { $_ => $detail->$_() } qw(x value lo hi f_lo f_hi reason);
    $fields{reason} =~ s/\x00.*\z//sx;
    @fields{qw(best iterations evaluations)} = @{$best} if $status == 4 && $best;
    my $name = Math::RiceMath::Roots::FFI::status_name($status);
    $class->throw( %fields, status => $status, status_name => $name, message => $name );
    return;
}

sub _solve {    ## no critic (Subroutines::ProhibitManyArgs) -- Shared runner takes the solver kind and the public arguments.
    my ( $suffix, $name, $shape, $f, $a, $b, @rest ) = @_;
    my @start   = $shape eq 'f' ? () : ( shift @rest );
    my $options = _setup( $suffix, {@rest} );
    my $width   = $suffix ? '32' : q{};
    my $out     = "Math::RiceMath::Roots::FFI::Result$width"->new;
    my $detail  = "Math::RiceMath::Roots::FFI::Detail$width"->new;
    my $state   = {};
    my $call    = _callback( $suffix, $shape, $f, $state );
    my $status  = Math::RiceMath::Roots::FFI->can("solve_$name$suffix")
        ->( $call, undef, $a, $b, @start, $options, $out, $detail );
    _finish( $status, $state, $detail, [ $out->root, $out->iterations, $out->evaluations ] );
    my %result = map { $_ => $out->$_() } qw(root value lo hi iterations evaluations);
    $result{stop} = (qw(none exact_zero tolerance no_progress))[ $out->stop ];
    return \%result;
}

sub _run_native {    ## no critic (Subroutines::ProhibitManyArgs, Subroutines::ProhibitUnusedPrivateSubroutines) -- Test-only native entry accepts callback and context pointers with solver arguments.
    my ( $method, $type, $fn_pointer, $ctx_pointer, $a, $b, @args ) = @_;
    my $suffix      = $type eq 'f32' ? '_f32'  : q{};
    my $width       = $suffix        ? '32'    : q{};
    my $number      = $suffix        ? 'float' : 'double';
    my $expansion   = $method eq 'expand_bracket';
    my @start       = $method eq 'newton' || $method eq 'halley' ? ( shift @args ) : ();
    my $record_type = $expansion                                 ? 'Bracket'       : 'Result';
    my $out         = "Math::RiceMath::Roots::FFI::$record_type$width"->new;
    my $detail      = "Math::RiceMath::Roots::FFI::Detail$width"->new;
    my @types       = ( 'opaque', 'opaque', $number, $number );
    my @tail;

    if ($expansion) {
        push @types, $number, 'uint32';
        @tail = @args;
    }
    else {
        push @types, $number if @start;
        push @types, "Options$suffix";
        @tail = ( @start, _setup( $suffix, {@args} ) );
    }
    push @types, "$record_type$suffix", "Detail$suffix";
    my $call   = $ffi->function( "rm_roots_${method}_detail$suffix", \@types, 'sint32' );
    my $status = $call->call( $fn_pointer, $ctx_pointer, $a, $b, @tail, $out, $detail );
    _finish( $status, {}, $detail,
        $expansion ? undef : [ $out->root, $out->iterations, $out->evaluations ] );
    return { map { $_ => $out->$_() } qw(lo hi f_lo f_hi evaluations) } if $expansion;
    my %result = map { $_ => $out->$_() } qw(root value lo hi iterations evaluations);
    $result{stop} = (qw(none exact_zero tolerance no_progress))[ $out->stop ];
    return \%result;
}

sub _expand {
    my ( $suffix, $f, $a, $b, %opt ) = @_;
    my $width  = $suffix ? '32' : q{};
    my $out    = "Math::RiceMath::Roots::FFI::Bracket$width"->new;
    my $detail = "Math::RiceMath::Roots::FFI::Detail$width"->new;
    my $state  = {};
    for my $key ( keys %opt ) {
        croak "Unknown option: $key\n" if $key !~ /\A(?:factor|max_steps)\z/x;
    }
    my $call   = _callback( $suffix, 'f', $f, $state );
    my $status = Math::RiceMath::Roots::FFI->can("solve_expand_bracket$suffix")
        ->( $call, undef, $a, $b, $opt{factor} // 2, $opt{max_steps} // 60, $out, $detail );
    _finish( $status, $state, $detail, undef );
    return { map { $_ => $out->$_() } qw(lo hi f_lo f_hi evaluations) };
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

=head2 brent / toms748 / chandrupatla / itp / ridders (and C<_f32> twins)

C<brent($f, $a, $b, %opt)> takes the options of C<bisect> and returns the same hash ref.
Errors are those of C<bisect>. Evaluations: brent and chandrupatla use the two endpoints
plus one per iteration; toms748 at most four per iteration after the first; itp up to two
initial plus one per iteration; ridders two initial plus at most two per iteration.

=head2 newton / halley (and C<_f32> twins)

C<newton($f, $a, $b, $x0, %opt)>: C<$f> returns C<($value, $d1)>. C<halley> is the same with
C<$f> returning C<($value, $d1, $d2)>. Result as C<bisect>. A NaN derivative makes the solver
bisect. A callback returning too few values is an error of the caller: the wrapper saves a
message, returns NaN, and throws after the C call. Evaluations: one callback per iteration
plus the endpoints.

=head2 expand_bracket / expand_bracket_f32

C<expand_bracket($f, $a, $b, factor =E<gt> 2, max_steps =E<gt> 60)> returns C<lo>, C<hi>,
C<f_lo>, C<f_hi>, C<evaluations> (at most 2 + 2*max_steps). Throws C<NoSignChange> or
C<InvalidInput>.

=head1 ERRORS

Throws L<Math::RiceMath::Roots::Error> subclasses with C status and detail accessors.
Non-numeric callbacks throw a message; callback exceptions retain identity.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
