function result = bisect(f, a, b, opts)
    % BISECT Find a bracketed zero by bisection in double or single precision.
    % Copyright (c) 2026 Kevin J. Rice
    % Usage: r = ricemath.roots.bisect(f, a, b, opts).
    % Inputs: handle, ends, optional options. Output: root struct.
    % Errors: ricemath:roots:<status_name>, or the original callback exception.
    if nargin < 4
        opts = ricemath.roots.default_options(class(a));
    end
    % Octave does not resolve private functions inside package directories.
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    result = call_solver('bisect', f, a, b, opts);
end
