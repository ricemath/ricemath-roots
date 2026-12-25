function b = root_bound(c)
    % ROOT_BOUND Usage: b = ricemath.roots.root_bound(c).
    % Output: A bound b so that every real root is in [-b, b]. Errors: invalid_input, overflow
    %   (ricemath:roots:<status>).
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    b = sturm_call('root_bound', c);
end
