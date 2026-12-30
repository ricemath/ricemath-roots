function bounds = polynomial_root_errors(coefficients, z)
    % POLYNOMIAL_ROOT_ERRORS Distance bound of each given root of a real polynomial.
    % Usage: bounds = ricemath.roots.polynomial_root_errors(c, z).
    % c: constant term first; z: numel(c)-1 roots.
    % Output: real row, same class as c. Errors: ricemath:roots:<status_name>.
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    bounds = call_poly('poly_errors', coefficients, z);
end
