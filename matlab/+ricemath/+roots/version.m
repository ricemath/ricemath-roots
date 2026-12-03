function value = version()
    % Copyright (c) 2026 Kevin J. Rice
    % VERSION Return the Rust core version string.
    % Usage: value = ricemath.roots.version(). Inputs: none. Output: version text.
    % Errors: a missing MEX gateway raises the host's loading error.
    value = ricemath_roots_mex('version');
end
