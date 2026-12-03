function opts = default_options(type)
    % DEFAULT_OPTIONS Return the C library defaults for double or single.
    % Copyright (c) 2026 Kevin J. Rice
    % Usage: opts = ricemath.roots.default_options(type).
    % Input: precision (default double). Output: options struct.
    % Errors: ricemath:roots:invalid_input.
    if nargin == 0
        type = 'double';
    end
    opts = ricemath_roots_mex('default_options', type);
end
