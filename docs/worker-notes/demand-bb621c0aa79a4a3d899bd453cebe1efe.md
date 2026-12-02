I will inspect the merged pyo3 implementation and the reported function budget.
I will reduce unnecessary functions while preserving the task API and tests.
I will run focused pyo3 checks and the declared project gate, recording results here.
Baseline: all 4 pyo3 cases passed in 0.06 s; counted 15 functions. Inlined single-use error/result helpers and combined package checks to reach 12 without dropping assertions.
