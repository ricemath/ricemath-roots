function [z, sweeps] = polynomial_roots(coefficients, max_iter)
    % POLYNOMIAL_ROOTS All roots of a real polynomial as a complex row.
    % Usage: [z, sweeps] = ricemath.roots.polynomial_roots(c, max_iter).
    % c: constant term first; max_iter default 100.
    % Output: complex row of numel(c)-1 roots and the sweep count.
    % Errors: ricemath:roots:<status_name>.
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    if nargin < 2
        max_iter = 100;
    end
    [z, sweeps] = call_poly('poly_roots', coefficients, max_iter);
end
