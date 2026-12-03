% Tests for the MATLAB/Octave bisection binding.
%!test
%! for precision = {'double', 'single'}
%!   cast_end = str2func(precision{1});
%!   r = ricemath.roots.bisect(@(x) x.^3 - 2*x - 5, cast_end(2), cast_end(3));
%!   assert(isa(r.root, precision{1}));
%!   assert(r.lo <= r.root && r.root <= r.hi);
%!   assert(abs(double(r.root) - 2.0945514815423265) < 2e-6);
%!   assert(r.evaluations == r.iterations + 2);
%!   assert(any(strcmp(r.stop, {'exact_zero', 'tolerance', 'no_progress'})));
%! end
%!test
%! try
%!   ricemath.roots.bisect(@(x) x.^2 + 1, -1, 1);
%!   error('test:missing', 'Expected no_sign_change');
%! catch err
%!   assert(strcmp(err.identifier, 'ricemath:roots:no_sign_change'));
%! end
%!test
%! try
%!   ricemath.roots.bisect(@(x) error('my:id', 'callback failed'), 2, 3);
%!   error('test:missing', 'Expected callback exception');
%! catch err
%!   assert(strcmp(err.identifier, 'my:id'));
%! end
%!test
%! text = fileread('Cargo.toml');
%! token = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(strcmp(ricemath.roots.version(), token{1}));
