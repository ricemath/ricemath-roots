function opts = default_options(type)
    % DEFAULT_OPTIONS Return the C library defaults.
    % Usage: opts = default_options(type). Input: single/double. Output: options. Errors: bad type.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        type = 'double';
    end
    opts = ricemath_roots_mex('default_options', type);
end
