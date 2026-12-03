function varargout = halley(f, a, b, x_start, opts)
    % HALLEY Find a bracketed zero and derivatives.
    % Usage: [r, err] = ricemath.roots.halley(f, a, b, x_start, opts).
    % Output: result, optional error struct. Errors: core status or callback exception.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin < 5
        opts = ricemath.roots.default_options(class(a));
    end
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    [varargout{1:nargout}] = call_solver('halley', f, a, b, opts, x_start);
end
