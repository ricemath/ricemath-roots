function test_pkg(worker)
    % TEST_PKG Build and install a binary Octave package without source path fallbacks.
    % Usage: test_pkg(). No inputs or outputs. Errors: packaging or assertion failures.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        previous = getenv('RICEMATH_ROOTS_PACKAGE_TEST');
        previous_mex = getenv('RICEMATH_ROOTS_PACKAGE_MEX');
        mex_environment = onCleanup(@() setenv('RICEMATH_ROOTS_PACKAGE_MEX', previous_mex));
        setenv('RICEMATH_ROOTS_PACKAGE_MEX', which('ricemath_roots_mex'));
        environment = onCleanup(@() setenv('RICEMATH_ROOTS_PACKAGE_TEST', previous));
        setenv('RICEMATH_ROOTS_PACKAGE_TEST', pwd());
        command = ['octave --no-gui --no-window-system --norc --quiet --eval "' ...
                   'cd(getenv(''RICEMATH_ROOTS_PACKAGE_TEST'')); ' ...
                   'addpath(fullfile(pwd(), ''matlab/tests'')); test_pkg(true)"'];
        [status, output] = system(command);
        assert(status == 0, output);
        return
    end
    assert(worker);
    addpath(fullfile(pwd(), 'matlab'), fileparts(getenv('RICEMATH_ROOTS_PACKAGE_MEX')));
    saved.path = path();
    saved.folder = tempname();
    mkdir(saved.folder);
    folder_cleanup = onCleanup(@() rmdir(saved.folder, 's'));
    mex_file = which('ricemath_roots_mex');
    assert(~isempty(mex_file));
    addpath(fullfile(pwd(), 'matlab/pkg'));
    archive = build_pkg(fullfile(saved.folder, 'build'), mex_file);
    assert(exist(archive, 'file') == 2);
    pkg('prefix', fullfile(saved.folder, 'prefix'), fullfile(saved.folder, 'arch'));
    pkg('local_list', fullfile(saved.folder, 'local_list'));
    pkg('global_list', fullfile(saved.folder, 'global_list'));
    cleanup = onCleanup(@() restore_package(saved));
    pkg('install', '-local', archive);
    installed = pkg('list');
    assert(numel(installed) == 1);
    assert(strcmp(installed{1}.name, 'ricemath-roots'));
    assert(strcmp(installed{1}.version, ricemath.roots.version()));
    rmpath(fileparts(mex_file));
    rmpath(fullfile(pwd(), 'matlab'));
    clear ricemath_roots_mex;
    pkg('load', 'ricemath-roots');
    assert(strncmp(which('ricemath.roots.brent'), saved.folder, numel(saved.folder)));
    assert(strncmp(which('ricemath_roots_mex'), saved.folder, numel(saved.folder)));
    r = ricemath.roots.brent(@(x) x.^2 - 2, 0, 2);
    assert(abs(r.root - sqrt(2)) < 1e-11);
    pkg('uninstall', '-local', 'ricemath-roots');
    assert(isempty(pkg('list')));
end

function restore_package(saved)
    % This runs in an isolated Octave process; all registries remain temporary.
    packages = pkg('list');
    if any(cellfun(@(p) strcmp(p.name, 'ricemath-roots') && ...
                   strncmp(p.dir, saved.folder, numel(saved.folder)), packages))
        pkg('uninstall', '-local', 'ricemath-roots');
    end
    clear ricemath_roots_mex;
    path(saved.path);
end

%!test
%! % Given a built MEX, when packaged and locally installed, then the installed solver works.
%! test_pkg();

%!test
%! % Given repository output paths, when packaging, then reject them before staging writes.
%! original_path = path();
%! cleanup = onCleanup(@() path(original_path));
%! addpath(fullfile(pwd(), 'matlab/pkg'));
%! for folder = {pwd(), fullfile(pwd(), 'matlab')}
%!   try
%!     build_pkg(folder{1}, which('ricemath_roots_mex'));
%!     error('test:missing', 'Expected protected output error');
%!   catch err
%!     assert(strcmp(err.message, 'Output directory must be outside the repository'));
%!   end
%! end
