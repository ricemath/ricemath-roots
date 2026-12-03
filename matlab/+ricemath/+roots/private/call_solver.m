function result = call_solver(name, f, a, b, opts)
    % CALL_SOLVER Validate options, guard callbacks, and translate C results.
    % Usage: result = call_solver(name, f, a, b, opts). Inputs: solver, handle, ends, options.
    % Output: root struct. Errors: core status identifier or callback exception.
    % Copyright (c) 2026 Kevin J. Rice
    fields = {'xtol', 'rtol', 'max_iter'};
    if ~isa(f, 'function_handle') || ~isstruct(opts) || ~isscalar(opts) || ...
            ~isequal(sort(fieldnames(opts)), sort(fields'))
        error('ricemath:roots:invalid_input', 'Expected handle and xtol, rtol, max_iter options');
    end
    callback_error('push');
    cleanup = onCleanup(@() callback_error('pop'));
    [status, result, detail] = ricemath_roots_mex(name, @(x) guard(f, x), a, b, ...
                                                  opts.xtol, opts.rtol, opts.max_iter);
    err = callback_error('get');
    if ~isempty(err)
        rethrow(err);
    end
    if ~strcmp(status, 'ok')
        messages.no_sign_change = { ...
                                   'no sign change in the bracket [%g, %g]: f(lo) = %g, f(hi) = %g', ...
                                   detail.lo, detail.hi, detail.f_lo, detail.f_hi};
        messages.non_finite_value = {'the function returned %g at x = %g', detail.value, detail.x};
        messages.invalid_input = {'invalid input: %s', detail.reason};
        messages.iteration_limit = { ...
                                    ['iteration limit reached after %d iterations: best estimate %g in [%g, %g]'], ...
                                    result.iterations, detail.x, detail.lo, detail.hi};
        args = messages.(status);
        error(['ricemath:roots:' status], args{:});
    end
    stops = {'exact_zero', 'tolerance', 'no_progress'};
    result.stop = stops{result.stop};
end
