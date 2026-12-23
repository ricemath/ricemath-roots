I will inspect the WASM build and loader, then add a SIMD128 pilot with bit comparisons.
I will measure both builds at the requested batch sizes and use the measured threshold for packaging.
I will document the decision and validate with focused Node tests and the repository gate.
Added fallback/override tests first; building the normal module to confirm they fail before the loader change. Candidate builds use separate target directories and explicit target features.
