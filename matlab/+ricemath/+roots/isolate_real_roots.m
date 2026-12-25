function iv = isolate_real_roots(c)
    % ISOLATE_REAL_ROOTS Usage: iv = ricemath.roots.isolate_real_roots(c).
    % Output: k-by-2 matrix of intervals (lo, hi], one per root. Errors: invalid_input, overflow
    %   (ricemath:roots:<status>).
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    iv = sturm_call('isolate_real_roots', c);
end
