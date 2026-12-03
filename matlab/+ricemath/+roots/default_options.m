function opts = default_options(type)
    % Copyright (c) 2026 Kevin J. Rice
    % DEFAULT_OPTIONS Return the C library defaults for double or single.
    % Usage: opts = ricemath.roots.default_options(type): precision (default double) to options struct.
    % Errors: ricemath:roots:invalid_input.
    if nargin == 0
        type = 'double';
    end
    opts = ricemath_roots_mex('default_options', type);
end
