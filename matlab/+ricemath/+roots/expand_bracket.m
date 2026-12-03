function varargout = expand_bracket(f, a, b, factor, max_steps)
    % EXPAND_BRACKET Find a bracketed zero or expanded interval.
    % Usage: [r, err] = ricemath.roots.expand_bracket(f, a, b, factor, max_steps).
    % Output: result, optional error struct. Errors: core status or callback exception.
    % Copyright (c) 2026 Kevin J. Rice
    opts = ricemath.roots.default_options(class(a));
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    [varargout{1:nargout}] = call_solver('expand_bracket', f, a, b, opts, factor, max_steps);
end
