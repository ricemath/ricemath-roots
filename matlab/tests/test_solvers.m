function test_solvers()
    % TEST_SOLVERS Check solver results, structured errors, and callback propagation.
    % Usage: test this file with Octave test(). No inputs or outputs. Errors: assertions.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected root bits from one scalar Rust solver run through the C ABI (R9 callbacks).
%! expected = {'4000c1a435081d9e', '4000c1a4350819e4', '4000c1a435081c91', ...
%!             '4000c1a4350819e3', '4000c1a4350819e3', '3ff6a09e667f3bcc', '3ff6a09e667f3bcc'; ...
%!             '40060d22', '40060d21', '40060d22', '40060d22', '40060d22', '3fb504f3', '3fb504f3'};
%! precision = 0;
%! methods = {'brent', 'toms748', 'chandrupatla', 'itp', 'ridders', 'newton', 'halley'};
%! for type = {'double', 'single'}
%!   precision = precision + 1;
%!   cast_end = str2func(type{1});
%!   for k = 1:numel(methods)
%!     solver = str2func(['ricemath.roots.' methods{k}]);
%!     f = @(x) double(x).^3 - 2*double(x) - 5;
%!     args = {f, cast_end(2), cast_end(3)};
%!     if k > 5
%!       args = {@(x) deal(double(x).^2 - 2, 2*double(x), 2), ...
%!               cast_end(0), cast_end(2), cast_end(1)};
%!       if k == 6
%!         args{1} = @(x) deal(double(x).^2 - 2, 2*double(x));
%!       end
%!     end
%!     [r, err] = solver(args{:});
%!     assert(isempty(err));
%!     assert(isa(r.root, type{1}));
%!     assert(num2hex(r.root), expected{precision, k});
%!   end
%! end
%!test
%! % Given invalid runs, when using two outputs, then preserve C detail and Rust words.
%! solver = @ricemath.roots.brent;
%! [r, err] = solver(@(x) x.^2 + 1, -1, 1);
%! assert(isempty(r) && err.status == 1 && strcmp(err.status_name, 'no_sign_change'));
%! assert([err.lo err.hi err.f_lo err.f_hi], [-1 1 2 2]);
%! assert(err.message, 'no sign change in the bracket [-1, 1]: f(lo) = 2, f(hi) = 2');
%! try
%!   solver(@(x) x.^2 + 1, -1, 1);
%!   error('test:missing', 'Expected exception');
%! catch caught
%!   assert(caught.identifier, 'ricemath:roots:no_sign_change');
%!   assert(caught.message, err.message);
%! end
%! [r, err] = solver(@(x) x, NaN, 1);
%! assert(isempty(r) && err.status == 3);
%! assert(err.reason, 'the bracket ends must be finite');
%! opts = ricemath.roots.default_options(); opts.max_iter = 1;
%! [r, err] = solver(@(x) x.^3 - 2*x - 5, 2, 3, opts);
%! assert(isempty(r) && err.status == 4 && err.iterations == 1 && err.evaluations == 3);
%! assert(err.best >= err.lo && err.best <= err.hi);
%! for value = {NaN, Inf, -Inf}
%!   [r, err] = solver(@(x) value{1}, -1, 1);
%!   assert(isempty(r) && err.status == 2 && err.x == -1);
%!   assert(err.message, ['the function returned ' strrep(num2str(value{1}), 'Inf', 'inf') ...
%!                        ' at x = -1']);
%! end
%!test
%! % Given expansion and bad derivative callbacks, then return a bracket or rethrow.
%! for type = {'double', 'single'}
%!   cast_end = str2func(type{1});
%!   [r, err] = ricemath.roots.expand_bracket(@(x) x - 10, cast_end(0), cast_end(1), 2, 8);
%!   assert(isempty(err) && r.lo <= 10 && r.hi >= 10 && r.evaluations == 12);
%!   assert(isa(r.lo, type{1}));
%! end
%! for method = {'newton', 'halley'}
%!   solver = str2func(['ricemath.roots.' method{1}]);
%!   caught = false;
%!   try
%!     [r, err] = solver(@(x) x.^2 - 2, 0, 2, 1);
%!   catch err
%!     caught = true;
%!     assert(~strncmp(err.identifier, 'ricemath:roots:', 15));
%!   end
%!   assert(caught);
%! end
