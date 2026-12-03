function result = bisect(f, a, b, opts)
% BISECT Find a bracketed zero by bisection in double or single precision.
% Usage: r = ricemath.roots.bisect(f, a, b, opts). Inputs: handle, ends, optional options.
% Output: root, value, lo, hi, iterations, evaluations, stop struct.
% Errors: ricemath:roots:<status_name>, or the original callback exception.
    if nargin < 4
        opts = ricemath.roots.default_options(class(a));
    end
    result = call_solver('bisect', f, a, b, opts);
end
