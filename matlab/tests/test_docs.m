function test_docs(document)
    % TEST_DOCS Check the documented script, output, and public API coverage.
    % Usage: test_docs(document). Optional document text. Output: none. Errors: mismatch line.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        document = fileread('docs/matlab.md');
    end
    script = fileread('matlab/examples/example.m');
    example = regexp(document, '## Quick start\n.*?```matlab\n(.*?)```', 'tokens', 'once');
    assert(~isempty(example), 'Missing MATLAB example block');
    compare_lines(example{1}, script, 'script');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    output = regexp(document, [marker '\s*```text\n(.*?)```'], 'tokens', 'once');
    assert(~isempty(output), 'Missing expected output block');
    actual = evalc(script);
    compare_lines(output{1}, actual, 'output');
    functions = dir('matlab/+ricemath/+roots/*.m');
    for k = 1:numel(functions)
        [~, name] = fileparts(functions(k).name);
        assert(~isempty(strfind(document, ['`' name '`'])), ['Undocumented function: ' name]);
    end
    sections = {'Install', 'Quick start', 'Functions', 'Errors', 'Number types', ...
                'Accuracy', 'Release notes', 'Help', 'Technical notes'};
    for k = 1:numel(sections)
        assert(~isempty(strfind(document, ['## ' sections{k}])));
    end
    assert(isempty(strfind(document, 'TODO')));
    assert(~isempty(strfind(document, 'not run by the gate')));
end

function compare_lines(expected, actual, label)
    want = regexp(expected, '\n', 'split');
    got = regexp(actual, '\n', 'split');
    for k = 1:max(numel(want), numel(got))
        if k > numel(want) || k > numel(got) || ~strcmp(want{k}, got{k})
            error('ricemath:docs:mismatch', '%s line %d differs', label, k);
        end
    end
end

%!test
%! % Given the guide, when the example runs, then its source and output match exactly.
%! test_docs();
%!test
%! % Given a changed output line, when checked, then report the first differing line.
%! document = fileread('docs/matlab.md');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! changed = strrep(document, [marker sprintf('\n```text\n')], ...
%!                   [marker sprintf('\n```text\nchanged ')]);
%! assert(~strcmp(changed, document));
%! try
%!   test_docs(changed);
%!   error('test:missing', 'Expected output mismatch');
%! catch err
%!   assert(strcmp(err.identifier, 'ricemath:docs:mismatch'));
%!   assert(strcmp(err.message, 'output line 1 differs'));
%! end
