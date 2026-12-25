function n = polynomial_roots_work_len(degree)
    % POLYNOMIAL_ROOTS_WORK_LEN Work buffer length for a polynomial of the given degree.
    % Usage: n = ricemath.roots.polynomial_roots_work_len(degree). Input: nonnegative integer.
    % Output: double scalar. Errors: ricemath:roots:invalid_input.
    % Copyright (c) 2026 Kevin J. Rice
    n = ricemath_roots_mex('poly_work_len', degree);
end
