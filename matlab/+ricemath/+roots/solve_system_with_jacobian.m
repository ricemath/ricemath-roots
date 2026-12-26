function varargout = solve_system_with_jacobian(f, jac, x_start, varargin)
    % SOLVE_SYSTEM_WITH_JACOBIAN Usage:
    % [x, fx, info] = ricemath.roots.solve_system_with_jacobian(f, jac, x_start, opts).
    % Output: solution, residual vector, info struct. Errors: core status or callback exception.
    % Copyright (c) 2026 Kevin J. Rice
    if exist('OCTAVE_VERSION', 'builtin')
        saved_path = path();
        cleanup = onCleanup(@() path(saved_path));
        addpath(fullfile(fileparts(mfilename('fullpath')), 'private'));
    end
    if isempty(varargin)
        opts = ricemath_roots_mex('system_default_options');
    else
        opts = varargin{1};
    end
    [varargout{1:nargout}] = call_system('solve_system_with_jacobian', f, jac, x_start, opts);
end
