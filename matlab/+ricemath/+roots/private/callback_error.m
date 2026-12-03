function value = callback_error(action, err)
    % CALLBACK_ERROR Save the first exception for each nested call.
    % Usage: value = callback_error(action, err). Action + error -> saved error. Errors: stack misuse.
    % Copyright (c) 2026 Kevin J. Rice
    persistent stack
    if strcmp(action, 'push')
        stack = [stack, {[]}];
    elseif strcmp(action, 'pop')
        stack(end) = [];
    elseif strcmp(action, 'set') && isempty(stack{end})
        stack{end} = err;
    end
    value = [];
    if ~strcmp(action, 'pop')
        value = stack{end};
    end
end
