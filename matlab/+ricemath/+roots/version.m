function value = version()
    % VERSION Return the Rust core version string.
    % Usage: value = ricemath.roots.version(). No inputs. Output: text. Errors: MEX loading.
    % Copyright (c) 2026 Kevin J. Rice
    value = ricemath_roots_mex('version');
end
