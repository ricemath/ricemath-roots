function r = real_roots(c)
    % REAL_ROOTS Usage: r = ricemath.roots.real_roots(c).
    % Output: k-by-2 matrix [root width], roots increasing. Errors: invalid_input, overflow
    %   (ricemath:roots:<status>).
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    r = sturm_call('real_roots', c);
end
