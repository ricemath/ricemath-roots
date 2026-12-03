% Tests for the MATLAB/Octave bisection binding.
%!test
%! % Expected bits from one scalar bisect run through the C ABI; f64 evaluation (R9).
%! expected = { ...
%!   {'4000c1a435082000', '3da10e0000000000', '4000c1a435081000', '4000c1a435082000'}, ...
%!   {'40060d20', 'b693fa32', '40060d20', '40060d24'}};
%! counts = [39, 41; 20, 22];
%! types = {'double', 'single'};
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
