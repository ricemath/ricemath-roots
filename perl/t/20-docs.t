package main;
use strict;
use warnings;
use Carp qw(croak);
use if !$^C, 'Test2::V0';
## no critic (Modules::ProhibitConditionalUseStatements) -- Syntax checks run without optional test dependencies.
use IPC::Open3 qw(open3);
use Symbol     qw(gensym);
require Math::RiceMath::Roots;

sub read_text {
    my ($path) = @_;
    open my $file, '<', $path or croak "$path: $!";
    my $text = do { local $/ = undef; <$file> };
    close $file or croak "$path: $!";
    return $text;
}

my $doc = read_text('docs/perl.md');
my ($program) = $doc =~ /```perl\n(.*?)```/sx;
is( $program, read_text('perl/examples/example.pl'), 'document contains the complete script' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $doc =~ /\Q$marker\E\s*```text\n(.*?)```/sx;
ok( defined $expected, 'document has marked expected output' );
my $output = gensym;
my $pid    = open3( undef, $output, $output, $^X, '-Iperl/lib', 'perl/examples/example.pl' );
my $actual = do { local $/ = undef; <$output> };
close $output or croak $!;
waitpid $pid, 0;
is( $?, 0, 'example exits successfully' );
my @actual   = split /\n/x, $actual, -1;
my @expected = split /\n/x, $expected // q{}, -1;
is( scalar @actual, scalar @expected, 'example output line count' );

for my $index ( 0 .. $#expected ) {
    is( $actual[$index], $expected[$index], 'example output line ' . ( $index + 1 ) );
}
for my $name (@Math::RiceMath::Roots::EXPORT_OK) {
    like( $doc, qr/`\Q$name\E`/x, "document names $name" );
}
for my $section (
    'Status', 'Why FFI::Platypus', 'Setup',          'API',
    'Errors', 'Bits',              'Lint and tests', 'Example'
    )
{
    my $heading = "## $section";
    like( $doc, qr/^\Q$heading\E$/mx, "section: $section" );
}
unlike( $doc, qr/\bTODO\b/x, 'document has no unfinished markers' );
done_testing();
1;
