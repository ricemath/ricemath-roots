function value = version()
    % VERSION Return the Rust core version string.
    % Usage: value = ricemath.roots.version(). No inputs. Output: text. Errors: MEX loading.
    % Errors: a missing MEX gateway raises the host's loading error.
    value = ricemath_roots_mex('version');
end
