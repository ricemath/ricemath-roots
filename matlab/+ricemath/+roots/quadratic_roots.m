function z = quadratic_roots(a, b, c)
    % QUADRATIC_ROOTS Both roots of a*x^2 + b*x + c as a complex row.
    % Usage: z = ricemath.roots.quadratic_roots(a, b, c).
    % Inputs: real scalars, a is not zero, one class.
    % Output: 1x2 complex row, same class. Errors: ricemath:roots:<status_name>.
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    z = call_poly('poly_quadratic', a, b, c);
end
