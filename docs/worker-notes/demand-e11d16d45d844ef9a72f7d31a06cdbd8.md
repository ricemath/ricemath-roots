# worker notes ROOTS-C-LIBRARY-NAME-HAS-NO-BUILD-FOLDER
- Plan: check capi/build.rs, capi/tests/library_name.rs failing tests (soname, full-path NEEDED), fix build/test.
- Then: c_package_files.py names, workflow otool/readelf check, docs, CHANGELOG.d line.
- Fixed library_name.rs: test now builds cdylib via cargo if missing. Running test.
- library_name tests pass (2/2). Next: workflow/package/tests check, commit.
- Done: tests pass, package names checked (linux soname, macos @rpath). glibc 2.34 claim not added: no released file offline. Committing.
