# demand-a7ab407d notes
Task: F11 newton step aps.12.11.dense1. Plan: compare f/fprime bits of aps12 in libm catalog vs numpy generator; if they differ, make oracle compute step from crate-like values, regenerate tsv, enable test; else record finding.
- f bits equal (-0x1.41255276cad98p-3); f' crate 0x1.76247297c4f14p-5 vs numpy ...13 (1 ulp); x-f/f' gives 4.533407304345191 with both f' in Python; now reading crate newton step
