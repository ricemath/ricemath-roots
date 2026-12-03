function [result, err] = call_solver(name, f, a, b, varargin)
    % CALL_SOLVER Guard callbacks and translate the selected C detail record.
    % Usage: [r, err] = call_solver(name, f, a, b, opts, extra...).
    % Output: result or empty and error detail. Errors: core status or callback exception.
    % Copyright (c) 2026 Kevin J. Rice
    extra = any(strcmp(name, {'newton', 'halley'})) + 2 * strcmp(name, 'expand_bracket');
    opts = ricemath.roots.default_options(class(a));
    if numel(varargin) > extra
        opts = varargin{end};
        varargin(end) = [];
    end
    fields = {'xtol', 'rtol', 'max_iter'};
    if ~isa(f, 'function_handle') || ~isstruct(opts) || ~isscalar(opts) || ...
            ~isequal(sort(fieldnames(opts)), sort(fields'))
        error('ricemath:roots:invalid_input', 'Expected handle and xtol, rtol, max_iter options');
    end
    callback_error('push');
    cleanup = onCleanup(@() callback_error('pop'));
    [status, result, detail] = ricemath_roots_mex(name, @(x) guard(f, x), a, b, ...
                                                  varargin{:}, opts.xtol, opts.rtol, opts.max_iter);
    err = callback_error('get');
    if ~isempty(err)
        rethrow(err);
    end
    if strcmp(status, 'ok')
        if isfield(result, 'stop')
            stops = {'exact_zero', 'tolerance', 'no_progress'};
            result.stop = stops{result.stop};
        end
        return
    end
    err = status_error(status, result, detail);
    result = [];
    if nargout < 2
        error(['ricemath:roots:' status], '%s', err.message);
    end
end

function err = status_error(status, result, d)
    err = struct('status', d.status, 'status_name', status, 'message', status);
    switch status
        case 'no_sign_change'
            fields = {'lo', 'hi', 'f_lo', 'f_hi'};
            err.message = sprintf(['no sign change in the bracket [%s, %s]: ' ...
                                   'f(lo) = %s, f(hi) = %s'], ...
                                  shortest(d.lo), shortest(d.hi), ...
                                  shortest(d.f_lo), shortest(d.f_hi));
        case 'non_finite_value'
            fields = {'x', 'value'};
            err.message = sprintf('the function returned %s at x = %s', ...
                                  shortest(d.value), shortest(d.x));
        case 'invalid_input'
            fields = {'reason'};
            err.message = ['invalid input: ' d.reason];
        case 'iteration_limit'
            fields = {'lo', 'hi'};
            err.best = d.x;
            err.iterations = result.iterations;
            err.evaluations = result.evaluations;
            err.message = sprintf(['iteration limit reached after %d iterations: ' ...
                                   'best estimate %s in [%s, %s]'], ...
                                  result.iterations, shortest(d.x), shortest(d.lo), shortest(d.hi));
        otherwise
            fields = {};
    end
    for k = 1:numel(fields)
        err.(fields{k}) = d.(fields{k});
    end
end

function text = shortest(value)
    if isnan(value)
        text = 'NaN';
    elseif isinf(value)
        text = 'inf';
        if value < 0
            text = '-inf';
        end
    else
        for digits = 1:17
            text = sprintf('%.*g', digits, value);
            if isequal(cast(str2double(text), class(value)), value)
                return
            end
        end
    end
end
