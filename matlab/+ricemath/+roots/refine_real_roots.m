function r = refine_real_roots(c, iv, tolerance)
    % REFINE_REAL_ROOTS Usage: r = ricemath.roots.refine_real_roots(c, iv, tolerance).
    % Output: k-by-2 matrix [root width]. Errors: invalid_input, overflow (ricemath:roots:<status>).
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    r = sturm_call('refine_real_roots', c, iv, tolerance);
end
