function n = count_positive_roots(c)
    % COUNT_POSITIVE_ROOTS Usage: n = ricemath.roots.count_positive_roots(c).
    % Output: The number of distinct positive real roots. Errors: invalid_input, overflow
    %   (ricemath:roots:<status>).
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    n = sturm_call('count_positive_roots', c);
end
