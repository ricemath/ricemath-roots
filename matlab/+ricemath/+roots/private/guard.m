function varargout = guard(f, x)
    % GUARD Catch callback errors before returning through C.
    % Usage: [v, ...] = guard(f, x). Inputs: handle and scalar. Outputs: values or NaN.
    % Errors: saved for the wrapper to rethrow.
    % Copyright (c) 2026 Kevin J. Rice
    varargout = repmat({NaN}, 1, nargout);
    if ~isempty(callback_error('get'))
        return
    end
    try
        [varargout{1:nargout}] = f(x);
        if any(~cellfun(@(v) isnumeric(v) && isreal(v) && isscalar(v), varargout))
            error('ricemath:roots:callback_result', 'Callback must return real numeric scalars');
        end
    catch err
        callback_error('set', err);
        varargout = repmat({NaN}, 1, nargout);
    end
end
