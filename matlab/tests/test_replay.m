function test_replay()
    % TEST_REPLAY Compare core catalog bits, arithmetic callbacks, and oracle routes.
    % Usage: test_replay(). Inputs: RICEMATH_ROOTS_CATALOG. Output: counts. Errors: differences.
    % Copyright (c) 2026 Kevin J. Rice
    catalog_path = getenv('RICEMATH_ROOTS_CATALOG');
    assert(~isempty(catalog_path), 'RICEMATH_ROOTS_CATALOG must name catalog_results.tsv');
    lines = strsplit(strtrim(fileread(catalog_path)), '\n');
    problems = cell(204, 1);
    differences = {};
    count = 0;
    public_count = 0;
    for line = lines
        fields = strsplit(line{1}, '\t');
        if strcmp(fields{1}, 'END')
            assert(count == str2double(fields{2}));
            continue
        end
        index = str2double(fields{3}) + 1;
        if strcmp(fields{1}, 'P')
            problems{str2double(fields{2}) + 1} = fields(3:end);
            continue
        end
        p = problems{index};
        type = 'double';
        if strcmp(fields{2}, 'f32')
            type = 'single';
        end
        [name, args, expected] = invocation(fields, p, type);
        [status, result, ~] = ricemath_roots_mex(name, uint32(index - 1), args{:});
        differences = compare(differences, status, result, expected, p{1}, name, type);
        count = count + 1;
        callback = arithmetic(p, name);
        if ~isempty(callback)
            solver = str2func(['ricemath.roots.' name]);
            try
                if strcmp(name, 'expand_bracket')
                    result = solver(callback, args{1:4});
                else
                    opts = ricemath.roots.default_options(type);
                    result = solver(callback, args{1:end - 3}, opts);
                    stops = {'exact_zero', 'tolerance', 'no_progress'};
                    result.stop = find(strcmp(result.stop, stops));
                end
                status = 'ok';
            catch err
                status = err.identifier(16:end);
            end
            differences = compare(differences, status, result, expected, p{1}, name, type);
            public_count = public_count + 1;
        end
    end
    assert(all(~cellfun(@isempty, problems)));
    [route_count, failures] = routes(problems);
    differences = [differences failures];
    fprintf('Octave replay: %d catalog lines, %d public calls, %d fixture solver runs\n', ...
            count, public_count, route_count);
    fprintf('%s\n', differences{1:min(10, numel(differences))});
    assert(isempty(differences), sprintf('Octave replay: %d differences', numel(differences)));
end

function [name, args, expected] = invocation(fields, p, type)
    a = cast(hex2num(p{3}), type);
    b = cast(hex2num(p{4}), type);
    opts = ricemath.roots.default_options(type);
    name = fields{4};
    expected = fields(5:end);
    args = {a, b};
    if strcmp(fields{1}, 'E')
        name = 'expand_bracket';
        args = {hex2num(fields{4}, type), hex2num(fields{5}, type), 2, 60};
        expected = fields(6:end);
    elseif any(strcmp(name, {'newton', 'halley'}))
        args{3} = cast(hex2num(p{5}), type);
    end
    args = [args {opts.xtol, opts.rtol, opts.max_iter}];
end

function differences = compare(differences, status, result, expected, id, name, type)
    names = {'ok', 'no_sign_change', 'non_finite_value', 'invalid_input', 'iteration_limit'};
    actual = repmat({'-'}, size(expected));
    actual{1} = num2str(find(strcmp(status, names)) - 1);
    if any(strcmp(status, {'ok', 'iteration_limit'}))
        keys = {'root', 'value', 'lo', 'hi', 'iterations', 'evaluations', 'stop'};
        if strcmp(name, 'expand_bracket')
            keys = {'lo', 'hi', 'f_lo', 'f_hi', 'evaluations'};
        end
        for k = 1:numel(keys)
            value = result.(keys{k});
            if any(strcmp(keys{k}, {'iterations', 'evaluations', 'stop'}))
                actual{k + 1} = num2str(value);
            elseif isnan(value)
                actual{k + 1} = 'nan';
            else
                actual{k + 1} = num2hex(cast(value, type));
            end
        end
    end
    if ~isequal(actual, expected)
        differences{end + 1} = sprintf('%s %s %s: %s != %s', ...
                                       id, name, type, strjoin(actual), strjoin(expected));
    end
end

function callback = arithmetic(p, name)
    n = 0;
    if ~strcmp(p{6}, '-')
        params = strsplit(p{6}, ',');
        n = hex2num(params{1});
    end
    functions.f1 = @(x) [x * (x - 1), 2 * x - 1, 2];
    functions.f2 = @(x) [x * x - 1, 2 * x, 2];
    functions.f3 = @(x) [x * (x - 1) * (x - 2) * (x - 3), ...
                         ((4 * x - 18) * x + 22) * x - 6, (12 * x - 36) * x + 22];
    functions.f4 = @(x) (x > 1) * (1 + 0.1 * x) + (x < 1) * (-1 + 0.1 * x);
    functions.f5 = @(x) (x ~= 1) / ((1 - x) + (x == 1));
    functions.aps07 = @(x) [(1 + (1 - n) * (1 - n)) * x - (1 - n * x) * (1 - n * x), ...
                            (1 + (1 - n) * (1 - n)) + 2 * n * (1 - n * x), -2 * n * n];
    functions.aps11 = @(x) [(n * x - 1) / ((n - 1) * x), 1 / ((n - 1) * x * x), -2 / ((n - 1) * x * x * x)];
    functions.fun1 = @(x) x * x * x - 2 * x - 5;
    functions.fun2 = @(x) 1 - 1 / (x * x);
    functions.fun3 = @(x) (x - 3) * (x - 3) * (x - 3);
    callback = [];
    if isfield(functions, p{2})
        callback = @(x) outputs(functions.(p{2}), double(x));
    end
end

function varargout = outputs(f, x)
    values = num2cell(f(x));
    varargout = values(1:nargout);
end

function [count, differences] = routes(problems)
    differences = {};
    count = 0;
    ids = cellfun(@(p) p{1}, problems, 'UniformOutput', false);
    for precision = 1:2
        type = 'double';
        file = 'problems.tsv';
        wanted = 204;
        if precision == 2
            type = 'single';
            file = 'problems_f32.tsv';
            wanted = 193;
        end
        lines = strsplit(strtrim(fileread(fullfile('tests', 'fixtures', file))), '\n');
        rows = 0;
        for line = lines
            f = strsplit(line{1}, '\t');
            if line{1}(1) == '#' || strcmp(f{1}, 'id')
                continue
            end
            rows = rows + 1;
            index = find(strcmp(f{1}, ids));
            assert(isscalar(index));
            p = problems{index};
            methods = {'bisect', 'brent', 'toms748', 'chandrupatla', 'itp', 'ridders'};
            if any(strcmp(p{2}, {'f1', 'f2', 'f3'})) || strncmp(p{2}, 'aps', 3)
                methods = [methods {'newton', 'halley'}];
            end
            for method = methods
                opts = ricemath.roots.default_options(type);
                args = {cast(str2double(f{4}), type), cast(str2double(f{5}), type)};
                if any(strcmp(method{1}, {'newton', 'halley'}))
                    args{3} = cast(str2double(f{6}), type);
                end
                [status, r, ~] = ricemath_roots_mex(method{1}, uint32(index - 1), ...
                                                    args{:}, opts.xtol, opts.rtol, opts.max_iter);
                root = str2double(f{7});
                h = str2double(f{11});
                s = 2 * max(abs(root) * double(eps(cast(1, type))), ...
                          double(realmin(type)) * double(eps(cast(1, type))));
                w = (double(r.hi) - double(r.lo)) * (r.stop ~= 1);
                ok = strcmp(status, 'ok') && abs(double(r.root) - root) <= w + h + s;
                for col = 9:10
                    if ~strcmp(f{col}, '-')
                        y = str2double(f{col});
                        ok = ok && abs(double(r.root) - y) <= w + 2 * h + 8 * 2^-52 * abs(y) + s;
                    end
                end
                if ~ok
                    differences{end + 1} = sprintf('%s %s %s: routes O/X', f{1}, method{1}, type);
                end
                count = count + 1;
            end
        end
        assert(rows == wanted);
    end
end

%!test
%! % Given core records and fixtures, when replayed, then match bits and routes O/X.
%! test_replay();
%!test
%! % Given no catalog path, when replay starts, then name the required variable.
%! original = getenv('RICEMATH_ROOTS_CATALOG');
%! cleanup = onCleanup(@() setenv('RICEMATH_ROOTS_CATALOG', original));
%! setenv('RICEMATH_ROOTS_CATALOG', '');
%! fail('test_replay()', 'RICEMATH_ROOTS_CATALOG');
