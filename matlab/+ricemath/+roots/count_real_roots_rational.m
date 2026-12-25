function n = count_real_roots_rational(num, den)
    % COUNT_REAL_ROOTS_RATIONAL Usage: n = ricemath.roots.count_real_roots_rational(num, den).
    % Output: Distinct real roots of num/den. Errors: invalid_input, overflow
    %   (ricemath:roots:<status>).
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    n = sturm_call('count_real_roots_rational', num, den);
end
