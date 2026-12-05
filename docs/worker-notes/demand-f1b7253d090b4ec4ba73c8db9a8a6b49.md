Investigate eight empty Python batch failures after the base merge.
Trace buffer validation and SIMD feature gating without changing the task plan.
Reproduce the failures, apply a narrow fix, and run focused coverage plus tools/gate.sh.
CodeGraph index contains no source symbols; inspected the named batch test and wrapper directly. Empty batches fail before the existing zero-length return; reproducing with a local extension build.
Empty array.array exports a null data pointer with valid typed, contiguous metadata. Building the extension to capture the exact PyBuffer error before changing validation.
