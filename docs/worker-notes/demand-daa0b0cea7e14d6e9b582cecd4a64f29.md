Attempt: fix post-check findings in python/setup.py.
- pyright: spawn() wants MutableSequence[StrPath | bytes]; annotate the command list with that element type.
- vulture: drop finalize_options/root_is_pure; setuptools bdist_wheel already sets it from has_ext_modules().
- Then rerun tools/gate.sh and check the wheel step is not SKIPPED.
