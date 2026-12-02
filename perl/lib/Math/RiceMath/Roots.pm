package Math::RiceMath::Roots;
use strict;
use warnings;
use Exporter     qw(import);
use Scalar::Util qw(looks_like_number);
use POSIX        qw(nan);
use Carp         qw(croak);
## no critic (Subroutines::RequireArgUnpacking) -- Forwarding wrappers and record accessors preserve argument lists.
our @EXPORT_OK = qw(default_options default_options_f32 bisect bisect_f32);
our $VERSION   = '0.1.0';
require Math::RiceMath::Roots::FFI;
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
    croak $exception if $failed;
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
 print $root->{root};

=head1 DESCRIPTION

Requires FFI::Platypus 2.x and the matching C library. Set C<RICEMATH_ROOTS_LIB>
to its path, or build the repository release library. Callbacks stay in Perl;
callback exceptions are caught before returning through C and rethrown unchanged.

=head2 default_options / default_options_f32

Return fresh hashes containing C<xtol>, C<rtol>, C<max_iter> for each precision.

=head2 bisect / bisect_f32

C<bisect($f, $a, $b, %options)> returns a hash containing C<root>, C<value>, C<lo>,
C<hi>, C<iterations>, C<evaluations>, and C<stop> (C<exact_zero>, C<tolerance>, or
C<no_progress>). The f32 variant rounds inputs and callback outputs to float.

=head1 ERRORS

Throws L<Math::RiceMath::Roots::Error> subclasses with C error details.
Non-numeric callback values throw a message; callback exceptions retain identity.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
