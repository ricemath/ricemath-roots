# Methods of src/batch.rs

## batch_kernel

Definition: returns the name of the kernel that the batch solvers use, as a static text. Without the feature
`simd` it is `"scalar"`. With the feature `simd` it is the name that `simd::kernel_name` gives for the
running machine. It has no input, no unit and no error.

`bisect_batch` and `chandrupatla_batch` are same-as entries: they run the plain solver rule on many intervals
at once and write one `Result` for each interval.
