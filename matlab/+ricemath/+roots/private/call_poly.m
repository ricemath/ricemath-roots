function [first, sweeps] = call_poly(command, varargin)
    % CALL_POLY Call a polynomial command of the MEX file and translate its status.
    % Usage: [z, sweeps] = call_poly(command, inputs...). Output: complex row or real bounds.
    % Errors: ricemath:roots:<status_name> with the reason of the core.
    % Copyright (c) 2026 Kevin J. Rice
    args = varargin;
    if strcmp(command, 'poly_errors')
        z = args{2};
        args = {args{1}, real(z(:).'), imag(z(:).')};
    end
    [status, one, two, sweeps, detail] = ricemath_roots_mex(command, args{:});
    if ~any(strcmp(status, {'ok'}))
        error(['ricemath:roots:' status], '%s', ['polynomial roots: ' status ': ' detail.reason]);
    end
    first = one;
    if strcmp(command, 'poly_errors')
        return
    end
    first = complex(one, two);
end
