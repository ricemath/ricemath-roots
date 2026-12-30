function flag = has_multiple_root(c)
    % HAS_MULTIPLE_ROOT Usage: flag = ricemath.roots.has_multiple_root(c).
    % Output: true when the polynomial has a multiple root. Errors: invalid_input, overflow
    %   (ricemath:roots:<status>).
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    flag = sturm_call('has_multiple_root', c) ~= 0;
end
