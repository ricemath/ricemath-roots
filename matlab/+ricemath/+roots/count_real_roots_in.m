function n = count_real_roots_in(c, a, b)
    % COUNT_REAL_ROOTS_IN Usage: n = ricemath.roots.count_real_roots_in(c, a, b).
    % Output: Distinct real roots in (a, b]; a and b are [numerator denominator]. Errors:
    %   invalid_input, overflow (ricemath:roots:<status>).
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    n = sturm_call('count_real_roots_in', c, a(1), a(2), b(1), b(2));
end
