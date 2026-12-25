function n = sign_changes(c)
    % SIGN_CHANGES Usage: n = ricemath.roots.sign_changes(c).
    % Output: The number of sign changes of the coefficients. Errors: invalid_input, overflow
    %   (ricemath:roots:<status>).
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    n = sturm_call('sign_changes', c);
end
