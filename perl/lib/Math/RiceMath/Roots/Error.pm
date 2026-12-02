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
1;

=head1 NAME

Math::RiceMath::Roots::Error - Root solver exceptions

=head1 DESCRIPTION

Exceptions provide C<status>, C<status_name>, and C<message>, and stringify to
C<message>. C<throw> takes named fields. Subclasses expose C<lo>, C<hi>, C<f_lo>,
C<f_hi> (NoSignChange), C<x>, C<value> (NonFiniteValue), C<reason> (InvalidInput),
and C<best>, C<lo>, C<hi>, C<iterations>, C<evaluations> (IterationLimit).
LibraryNotFound describes the attempted library paths. Statuses 5 through 7 use
the base class.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
