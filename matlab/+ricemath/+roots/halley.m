function varargout = halley(f, a, b, x_start, varargin)
    % HALLEY Find a bracketed zero and derivatives.
    % Usage: [r, err] = ricemath.roots.halley(f, a, b, x_start, opts).
    % Output: result, optional error struct. Errors: core status or callback exception.
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    [varargout{1:nargout}] = call_solver('halley', f, a, b, x_start, varargin{:});
end
