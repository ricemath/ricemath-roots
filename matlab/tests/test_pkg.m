function test_pkg()
    % TEST_PKG Build and install a binary Octave package without source path fallbacks.
    % Usage: test_pkg(). No inputs or outputs. Errors: packaging or assertion failures.
    % Copyright (c) 2026 Kevin J. Rice
    saved.path = path();
    [saved.prefix, saved.archprefix] = pkg('prefix');
    saved.local_list = pkg('local_list');
    saved.global_list = pkg('global_list');
    saved.folder = tempname();
    mkdir(saved.folder);
    folder_cleanup = onCleanup(@() rmdir(saved.folder, 's'));
    mex_file = which('ricemath_roots_mex');
    assert(~isempty(mex_file));
    addpath('matlab/pkg');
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
    rmpath('matlab');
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
    % Uninstall even after an assertion failure, then restore the original session.
    packages = pkg('list');
    if any(cellfun(@(p) strcmp(p.name, 'ricemath-roots') && ...
                   strncmp(p.dir, saved.folder, numel(saved.folder)), packages))
        pkg('uninstall', '-local', 'ricemath-roots');
    end
    clear ricemath_roots_mex;
    pkg('prefix', saved.prefix, saved.archprefix);
    pkg('local_list', saved.local_list);
    pkg('global_list', saved.global_list);
    path(saved.path);
end

%!test
%! % Given a built MEX, when packaged and locally installed, then the installed solver works.
%! test_pkg();
