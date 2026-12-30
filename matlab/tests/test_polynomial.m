function test_polynomial()
    % TEST_POLYNOMIAL Replay the polynomial fixture and test invalid input.
    % Usage: test this file with Octave test(). No inputs or outputs. Errors: assertions.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function rows = poly_rows()
%!  path = fullfile(pwd(), 'tests', 'fixtures_polynomial', 'polynomial_roots.tsv');
%!  lines = strsplit(strtrim(fileread(path)), "\n");
%!  rows = {};
%!  for k = 1:numel(lines)
%!    if isempty(lines{k}) || lines{k}(1) == '#' || strncmp(lines{k}, 'id', 2)
%!      continue
%!    end
%!    f = strsplit(lines{k}, "\t");
%!    row.id = f{1};
%!    row.c = str2double(strsplit(f{4}, ','));
%!    parts = strsplit(f{5}, ';');
%!    row.want = zeros(1, numel(parts));
%!    for j = 1:numel(parts)
%!      p = str2double(strsplit(parts{j}, ':'));
%!      row.want(j) = complex(p(1), p(2));
%!    end
%!    row.kappa = str2double(strsplit(f{6}, ';'));
%!    row.mult = str2double(strsplit(f{7}, ';'));
%!    rows{end + 1} = row;
%!  end
%!endfunction

%!function ok = poly_matches(row, z)
%!  ok = true; used = false(size(z)); n = numel(row.c) - 1;
%!  for k = 1:numel(row.want)
%!    d = abs(z - row.want(k)); d(used) = Inf;
%!    [best, j] = min(d); used(j) = true;
%!    tol = 16 * (4 * n * eps * row.kappa(k)) ^ (1 / row.mult(k)) + 4 * eps * abs(row.want(k));
%!    ok = ok && best <= tol;
%!  end
%!endfunction

%!test
%! % Given each fixture row, when the roots are computed, then they are within the Rust tolerance.
%! rows = poly_rows();
%! assert(numel(rows) > 0);
%! for k = 1:numel(rows)
%!   row = rows{k}; c = row.c;
%!   z = ricemath.roots.polynomial_roots(c);
%!   assert(poly_matches(row, z), row.id);
%!   b = ricemath.roots.polynomial_root_errors(c, z);
%!   assert(numel(b), numel(c) - 1);
%!   if numel(c) == 3
%!     assert(poly_matches(row, ricemath.roots.quadratic_roots(c(3), c(2), c(1))), row.id);
%!   elseif numel(c) == 4
%!     assert(poly_matches(row, ricemath.roots.cubic_roots(c(4), c(3), c(2), c(1))), row.id);
%!   end
%! end

%!test
%! % Given single precision input, when the roots are computed, then the result is single.
%! z = ricemath.roots.polynomial_roots(single([-2 0 1]));
%! assert(class(z), 'single');
%! assert(sort(real(z)), single([-sqrt(2) sqrt(2)]), 1e-6);

%!test
%! assert(ricemath.roots.polynomial_roots_work_len(4), 15);

%!error <invalid_input> ricemath.roots.quadratic_roots(0, 1, 1)
%!error <ricemath:roots:invalid_input|invalid_input> ricemath.roots.polynomial_roots([1 NaN 1])

%!test
%! % The error identifier is ricemath:roots:invalid_input.
%! id = '';
%! try
%!   ricemath.roots.quadratic_roots(0, 1, 1);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:roots:invalid_input');
