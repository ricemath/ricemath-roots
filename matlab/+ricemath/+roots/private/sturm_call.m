function value = sturm_call(name, varargin)
    % STURM_CALL Call the C real root count and isolation function and translate its status.
    % Usage: value = sturm_call(name, args...). Output: the C result. Errors:
    %   ricemath:roots:<status>.
    % Copyright (c) 2026 Kevin J. Rice
    [status, value, detail] = ricemath_roots_mex(name, varargin{:});
    if ~strcmp(status, 'ok')
        message = status;
        if strcmp(status, 'invalid_input')
            message = ['invalid input: ' detail.reason];
        end
        error(['ricemath:roots:' status], '%s', message);
    end
end
