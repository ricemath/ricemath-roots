function failures = run_tests()
    % RUN_TESTS Run Octave tests and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice
    % Usage: failures = run_tests(). Inputs: none. Output: failed test count.
    % Errors: test infrastructure failures propagate to the caller.
    files = [dir('matlab/tests/test_*.m'); dir('matlab/+ricemath/+roots/*.m')];
    failures = 0;
    total = 0;
    for k = 1:numel(files)
        [passed, count] = test(fullfile(files(k).folder, files(k).name), 'quiet');
        total = total + count;
        failures = failures + count - passed;
    end
    fprintf('MATLAB/Octave: %d tests, %d failures\n', total, failures);
end
