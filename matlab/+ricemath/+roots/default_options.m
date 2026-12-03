function opts = default_options(type)
    % DEFAULT_OPTIONS Return the C library defaults.
    % Usage: opts = ricemath.roots.default_options(type). Input: 'double' (default) or 'single'.
    % Output: options struct. Errors: ricemath:roots:invalid_input.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        type = 'double';
    end
    opts = ricemath_roots_mex('default_options', type);
end
