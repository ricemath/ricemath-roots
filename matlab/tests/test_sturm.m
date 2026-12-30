function test_sturm()
    % TEST_STURM Replay the Sturm fixtures through the real root count and isolation functions.
    % Usage: test this file with Octave test(). No inputs or outputs. Errors: assertion failures.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given tests/fixtures_sturm/sturm.tsv, when replayed, then counts and roots match or overflow.
%! lines = strsplit(strtrim(fileread(fullfile('tests', 'fixtures_sturm', 'sturm.tsv'))), '\n');
%! exact = 0;
%! for k = 1:numel(lines)
%!   if lines{k}(1) == '#' || strncmp(lines{k}, 'id', 2)
%!     continue
%!   end
%!   f = strsplit(lines{k}, '\t', 'CollapseDelimiters', false);
%!   c = str2double(strsplit(f{3}, ','));
%!   try
%!     assert(ricemath.roots.count_real_roots(c), str2double(f{4}));
%!     exact = exact + 1;
%!   catch err
%!     assert(strcmp(err.identifier, 'ricemath:roots:overflow'), [f{1} ' count: ' err.message]);
%!   end
%!   parts = strsplit(f{6}, ';');
%!   for j = 1:numel(parts)
%!     pn = strsplit(parts{j}, ':');
%!     ends = strsplit(pn{1}, ',');
%!     a = str2double(strsplit(ends{1}, '/'));
%!     b = str2double(strsplit(ends{2}, '/'));
%!     try
%!       assert(ricemath.roots.count_real_roots_in(c, a, b), str2double(pn{2}));
%!     catch err
%!       assert(strcmp(err.identifier, 'ricemath:roots:overflow'), [f{1} ' in: ' err.message]);
%!     end
%!   end
%!   want = str2double(strsplit(f{5}, ';'));
%!   want = want(~isnan(want));
%!   try
%!     r = ricemath.roots.real_roots(c);
%!     assert(size(r, 1), numel(want));
%!     if f{7}(1) == '1' && numel(want) > 0
%!       for q = 1:numel(want)
%!         others = abs(want([1:q-1, q+1:end]) - want(q));
%!         if isempty(others) || min(others) >= 1
%!           assert(abs(r(q, 1) - want(q)) <= 4 * eps * max(abs(want(q)), realmin), [f{1} ' root']);
%!         end
%!       end
%!     end
%!   catch err
%!     assert(strcmp(err.identifier, 'ricemath:roots:overflow'), [f{1} ' roots: ' err.message]);
%!   end
%! end
%! assert(exact >= 80);
%!test
%! c = [1 -3 0 1];
%! assert(ricemath.roots.count_real_roots(c), 3);
%! assert([ricemath.roots.count_positive_roots(c) ricemath.roots.count_negative_roots(c)], [2 1]);
%! assert(ricemath.roots.sign_changes(c), 2);
%! assert(ricemath.roots.has_multiple_root([2 -3 0 1]));
%! assert(ricemath.roots.root_bound(c), 4);
%! assert(ricemath.roots.count_real_roots_rational([-1 0 1], [4 1 1]), 2);
%! assert(ricemath.roots.count_real_roots_in_rational([-1 0 1], [4 1 1], [0 1], [1 1]), 1);
%! iv = ricemath.roots.isolate_real_roots(c);
%! assert(size(iv), [3 2]);
%! r = ricemath.roots.refine_real_roots(c, iv, 1e-12);
%! assert(r(1, 1), -1.879385241571817, 1e-9);
%!test
%! % Given invalid input, when called, then ricemath:roots:invalid_input is raised.
%! inputs = {ones(1, 33), [], [1.5 2]};
%! for k = 1:numel(inputs)
%!   try
%!     ricemath.roots.count_real_roots(inputs{k});
%!     error('test:missing', 'Expected exception');
%!   catch err
%!     assert(strcmp(err.identifier, 'ricemath:roots:invalid_input'));
%!   end
%! end
