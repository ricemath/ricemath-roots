function n = count_real_roots_in_rational(num, den, a, b)
    % COUNT_REAL_ROOTS_IN_RATIONAL Usage: n = ricemath.roots.count_real_roots_in_rational(num,
    %   den, a, b).
    % Output: Distinct real roots of num/den in (a, b]. Errors: invalid_input, overflow
    %   (ricemath:roots:<status>).
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    n = sturm_call('count_real_roots_in_rational', num, den, a(1), a(2), b(1), b(2));
end
