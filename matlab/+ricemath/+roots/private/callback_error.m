function value = callback_error(action, err)
    % CALLBACK_ERROR Keep the first callback exception for each nested solver call.
    % Copyright (c) 2026 Kevin J. Rice
    % Usage: value = callback_error(action, err): push/pop/get/set and error to saved exception.
    % Errors: internal stack misuse propagates.
    persistent stack
    if isempty(stack)
        stack = {};
    end
    if strcmp(action, 'push')
        stack{end + 1} = [];
    elseif strcmp(action, 'pop')
        stack(end) = [];
    elseif strcmp(action, 'set') && isempty(stack{end})
        stack{end} = err;
    end
    value = [];
    if ~isempty(stack)
        value = stack{end};
    end
end
