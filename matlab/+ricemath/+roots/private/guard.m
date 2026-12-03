function varargout = guard(f, x)
    % GUARD Catch callback errors before returning through the C library.
    % Copyright (c) 2026 Kevin J. Rice
    % Usage: [v, ...] = guard(f, x): user handle and scalar to values, or NaN on error.
    % Errors: saved for the wrapper to rethrow.
    varargout = repmat({NaN}, 1, nargout);
    if ~isempty(callback_error('get'))
        return
    end
    try
        [varargout{1:nargout}] = f(x);
        for k = 1:nargout
            if ~isnumeric(varargout{k}) || ~isreal(varargout{k}) || ~isscalar(varargout{k})
                error('ricemath:roots:callback_result', ...
                      'Callback must return real numeric scalars');
            end
        end
    catch err
        callback_error('set', err);
        varargout = repmat({NaN}, 1, nargout);
    end
end
