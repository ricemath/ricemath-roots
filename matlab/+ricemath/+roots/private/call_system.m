function [x, fx, info] = call_system(name, varargin)
    % CALL_SYSTEM Guard system callbacks and translate the result of the system solver.
    % Usage: [x, fx, info] = call_system(name, f, [jac,] x0, opts). Inputs: double vector x0.
    % Output: solution, residual vector, info struct. Errors: core status or callback exception.
    % Copyright (c) 2026 Kevin J. Rice
    stops = {'residual', 'step', 'no_progress', 'evaluation_limit'};
    nfun = 1 + double(strcmp(name, 'solve_system_with_jacobian'));
    if numel(varargin) ~= nfun + 2
        error('ricemath:roots:invalid_input', 'Expected functions, start vector and options');
    end
    fns = varargin(1:nfun);
    x0 = varargin{nfun + 1};
    opts = varargin{nfun + 2};
    fields = {'f_tol', 'x_tol', 'max_evals'};
    if ~all(cellfun(@(g) isa(g, 'function_handle'), fns)) || ~isa(x0, 'double') || ...
            ~isreal(x0) || ~isvector(x0) || isempty(x0) || ~isstruct(opts) || ~isscalar(opts) || ...
            ~isequal(sort(fieldnames(opts)), sort(fields'))
        error('ricemath:roots:invalid_input', ...
              'Expected handles, a real double start vector and f_tol, x_tol, max_evals options');
    end
    n = numel(x0);
    callback_error('push');
    cleanup = onCleanup(@() callback_error('pop'));
    g1 = @(v) guard_vector(fns{1}, v, [n, 1]);
    if nfun == 1
        [status, result, detail] = ricemath_roots_mex(name, g1, x0(:), ...
                                                      opts.f_tol, opts.x_tol, opts.max_evals);
    else
        g2 = @(v) guard_vector(fns{2}, v, [n, n]);
        [status, result, detail] = ricemath_roots_mex(name, g1, g2, x0(:), ...
                                                      opts.f_tol, opts.x_tol, opts.max_evals);
    end
    err = callback_error('get');
    if ~isempty(err)
        rethrow(err);
    end
    if ~strcmp(status, 'ok')
        message = sprintf('system solver stopped with status %s (core status %d)', ...
                          status, detail.status);
        error(['ricemath:roots:' status], '%s', message);
    end
    x = result.x;
    fx = result.fx;
    info = rmfield(result, {'x', 'fx'});
    info.stop = stops{info.stop};
end

function value = guard_vector(f, v, shape)
    % GUARD_VECTOR Catch callback errors before returning through C; NaN keeps the shape.
    % Usage: value = guard_vector(f, v, [rows, cols]). Output: real numeric array of that shape.
    value = NaN(shape);
    if ~isempty(callback_error('get'))
        return
    end
    try
        value = f(v);
        if ~(isnumeric(value) && isreal(value) && isequal(size(value), shape))
            error('ricemath:roots:callback_result', ...
                  'Callback must return a real numeric array of size %dx%d', shape(1), shape(2));
        end
    catch err
        callback_error('set', err);
        value = NaN(shape);
    end
end
