function test_bisect()
    % TEST_BISECT Exercise the bisection wrapper with Octave test blocks.
    % Usage: test this file with the Octave test function.
    % Inputs: none. Outputs: none. Errors: assertion failures from the tests below.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected bits from one scalar bisect run through the C ABI; f64 evaluation (R9).
%! expected = { ...
%!   {'4000c1a435082000', '3da10e0000000000', '4000c1a435081000', '4000c1a435082000'}, ...
%!   {'40060d20', 'b693fa32', '40060d20', '40060d24'}};
%! counts = [39, 41; 20, 22];
%! types = {'double', 'single'};
%! original_path = path();
%! for k = 1:2
%!   cast_end = str2func(types{k});
%!   f = @(x) double(x).^3 - 2*double(x) - 5;
%!   r = ricemath.roots.bisect(f, cast_end(2), cast_end(3));
%!   bit_type = 'uint64';
%!   want = hex2num(char(expected{k}));
%!   if k == 2
%!     bit_type = 'uint32';
%!     want = typecast(uint32(hex2dec(char(expected{k}))), 'single');
%!   end
%!   assert(isa(r.root, types{k}));
%!   assert(isequal(typecast([r.root r.value r.lo r.hi], bit_type), ...
%!                  typecast(want(:)', bit_type)));
%!   assert(isequal(double([r.iterations r.evaluations]), counts(k, :)));
%!   assert(strcmp(r.stop, 'tolerance'));
%!   assert(strcmp(path(), original_path));
%! end
%!test
%! functions = {@(x) x.^2 + 1, @(x) error('my:id', 'callback failed'), @(x) [1 2]};
%! identifiers = {'ricemath:roots:no_sign_change', 'my:id', 'ricemath:roots:callback_result'};
%! original_path = path();
%! for k = 1:numel(functions)
%!   try
%!     ricemath.roots.bisect(functions{k}, -1, 1);
%!     error('test:missing', 'Expected exception');
%!   catch err
%!     assert(strcmp(err.identifier, identifiers{k}));
%!     assert(strcmp(path(), original_path));
%!   end
%! end
%!test
%! text = fileread('Cargo.toml');
%! token = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(strcmp(ricemath.roots.version(), token{1}));
