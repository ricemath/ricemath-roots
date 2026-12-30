function n = count_negative_roots(c)
    % COUNT_NEGATIVE_ROOTS Usage: n = ricemath.roots.count_negative_roots(c).
    % Output: The number of distinct negative real roots. Errors: invalid_input, overflow
    %   (ricemath:roots:<status>).
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    n = sturm_call('count_negative_roots', c);
end
