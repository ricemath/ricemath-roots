function value = version()
    % VERSION Return the Rust core version string.
    % Copyright (c) 2026 Kevin J. Rice
    % Usage: value = ricemath.roots.version(). Inputs: none. Output: version text.
    % Errors: a missing MEX gateway raises the host's loading error.
    value = ricemath_roots_mex('version');
end
