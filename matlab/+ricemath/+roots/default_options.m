function opts = default_options(type)
% DEFAULT_OPTIONS Return the C library defaults for double or single.
% Usage: opts = ricemath.roots.default_options(type). Input: precision (default double).
% Output: xtol, rtol, max_iter struct. Errors: ricemath:roots:invalid_input.
    if nargin == 0
        type = 'double';
    end
    opts = ricemath_roots_mex('default_options', type);
end
