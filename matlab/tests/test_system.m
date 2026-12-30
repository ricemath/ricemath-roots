function test_system()
    % TEST_SYSTEM Check the system solvers against the reference data and invalid input.
    % Usage: test this file with Octave test(). No inputs or outputs. Errors: assertions.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the circle and hyperbola case of tests/systems_data/systems.tsv, when solved with a
%! % difference Jacobian and with the analytic one, then both give the reference root at 1e-9.
%! lines = strsplit(fileread('tests/systems_data/systems.tsv'), "\n");
%! row = find(cellfun(@(s) strcmp(strtok(s, "\t"), 'circle_hyperbola'), lines), 1);
%! assert(~isempty(row));
%! cells = strsplit(lines{row}, "\t", 'CollapseDelimiters', false);
%! x0 = str2double(strsplit(cells{3}, ';'));
%! root = str2double(strsplit(cells{5}, ';'));
%! f = @(x) [x(1)^2 + x(2)^2 - 4; x(1)*x(2) - 1];
%! jac = @(x) [2*x(1), 2*x(2); x(2), x(1)];
%! [x, fx, info] = ricemath.roots.solve_system(f, x0(:));
%! assert(max(abs(x(:) - root(:))) < 1e-9);
%! assert(max(abs(fx)) < 1e-9);
%! assert(strcmp(info.stop, 'residual') || strcmp(info.stop, 'step'));
%! [y, fy] = ricemath.roots.solve_system_with_jacobian(f, jac, x0(:));
%! assert(max(abs(y(:) - root(:))) < 1e-9);
%! assert(max(abs(y(:) - x(:))) < 1e-9);
%! assert(max(abs(fy)) < 1e-9);

%!test
%! % Given a one-value function that is not a handle, when solve_system is called, then the
%! % caller gets ricemath:roots:invalid_input.
%! err = [];
%! try
%!   ricemath.roots.solve_system(1, [1; 2]);
%! catch err
%! end
%! assert(strcmp(err.identifier, 'ricemath:roots:invalid_input'));
