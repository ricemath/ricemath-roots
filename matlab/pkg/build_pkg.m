function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage an Octave binary package outside the repository.
    % Usage: archive = build_pkg(out_dir, mex_file). Inputs: output dir and built MEX path.
    % Output: absolute tar.gz path. Errors: invalid paths, version mismatch, or filesystem errors.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = make_absolute_filename(out_dir);
    resolved = canonicalize_file_name(out_dir);
    if isempty(resolved)
        parent = canonicalize_file_name(fileparts(out_dir));
        assert(~isempty(parent), 'Output parent must exist');
        [~, leaf] = fileparts(out_dir);
        resolved = fullfile(parent, leaf);
    end
    assert(~strcmp(resolved, root) && ~strncmp(resolved, [root filesep], numel(root) + 1), ...
           'Output directory must be outside the repository');
    assert(exist(mex_file, 'file') ~= 0, 'Built MEX file is missing');
    metadata = fullfile(root, 'matlab', 'pkg');
    description = fileread(fullfile(metadata, 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\s]+)', 'tokens', 'once');
    cargo = regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                   'version = "([^"]+)"', 'tokens', 'once');
    assert(isequal(version, cargo), 'DESCRIPTION version must match Cargo.toml');
    mkdir(out_dir);
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    name = ['ricemath-roots-' version{1}];
    package = fullfile(stage, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_roots_mex.' mexext()]));
    for file = {'DESCRIPTION', 'INDEX'}
        copyfile(fullfile(metadata, file{1}), fullfile(package, file{1}));
    end
    for file = {'LICENSE-MIT', 'LICENSE-APACHE'}
        copyfile(fullfile(root, file{1}), fullfile(package, file{1}));
    end
    % Octave requires COPYING in addition to the original dual licence files.
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, stage);
end
