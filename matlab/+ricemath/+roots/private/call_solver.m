function result = call_solver(name, f, a, b, opts)
    % CALL_SOLVER Validate options, guard callbacks, and translate the C result.
    % Copyright (c) 2026 Kevin J. Rice
    % Usage: result = call_solver(name, f, a, b, opts). Inputs: solver, callback, ends, options.
    % Output: root result struct. Errors: core status identifier or saved callback exception.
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
        switch status
            case 'no_sign_change'
                message = sprintf(['no sign change in the bracket [%g, %g]: ' ...
                                   'f(lo) = %g, f(hi) = %g'], ...
                                  detail.lo, detail.hi, detail.f_lo, detail.f_hi);
            case 'non_finite_value'
                message = sprintf('the function returned %g at x = %g', detail.value, detail.x);
            case 'invalid_input'
                message = ['invalid input: ' detail.reason];
            case 'iteration_limit'
                message = sprintf(['iteration limit reached after %d iterations: ' ...
                                   'best estimate %g in [%g, %g]'], ...
                                  result.iterations, detail.x, detail.lo, detail.hi);
            otherwise
                message = status;
        end
        error(['ricemath:roots:' status], '%s', message);
    end
    stops = {'exact_zero', 'tolerance', 'no_progress'};
    result.stop = stops{result.stop};
end
