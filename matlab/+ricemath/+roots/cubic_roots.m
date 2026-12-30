function z = cubic_roots(a, b, c, d)
    % CUBIC_ROOTS All three roots of a*x^3 + b*x^2 + c*x + d as a complex row.
    % Usage: z = ricemath.roots.cubic_roots(a, b, c, d).
    % Inputs: real scalars, a is not zero, one class.
    % Output: 1x3 complex row, same class. Errors: ricemath:roots:<status_name>.
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    z = call_poly('poly_cubic', a, b, c, d);
end
