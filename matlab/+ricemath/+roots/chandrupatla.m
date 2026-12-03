function varargout = chandrupatla(f, a, b, opts)
    % CHANDRUPATLA Find a bracketed zero or expanded interval.
    % Usage: [r, err] = ricemath.roots.chandrupatla(f, a, b, opts).
    % Output: result, optional error struct. Errors: core status or callback exception.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin < 4
        opts = ricemath.roots.default_options(class(a));
    end
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    [varargout{1:nargout}] = call_solver('chandrupatla', f, a, b, opts);
end
