function result = bisect(f, a, b, opts)
    % Copyright (c) 2026 Kevin J. Rice
    % BISECT Find a bracketed zero by bisection in double or single precision.
    % Usage: r = ricemath.roots.bisect(f, a, b, opts): handle, ends, optional options to root struct.
    % Errors: ricemath:roots:<status_name>, or the original callback exception.
    if nargin < 4
        opts = ricemath.roots.default_options(class(a));
    end
    result = call_solver('bisect', f, a, b, opts);
end
