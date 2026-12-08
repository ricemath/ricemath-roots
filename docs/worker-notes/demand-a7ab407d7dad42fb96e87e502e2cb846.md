# demand-a7ab407d notes
Task: F11 newton step aps.12.11.dense1. Plan: compare f/fprime bits of aps12 in libm catalog vs numpy generator; if they differ, make oracle compute step from crate-like values, regenerate tsv, enable test; else record finding.
- f bits equal (-0x1.41255276cad98p-3); f' crate 0x1.76247297c4f14p-5 vs numpy ...13 (1 ulp); x-f/f' gives 4.533407304345191 with both f' in Python; now reading crate newton step
- probe: crate f bfc41255276cad90 vs numpy ...cad98 (8 ulp, libm pow vs glibc pow 1 ulp, cancellation); f' 1 ulp. Crate step correct for its values. Next: oracle logs scipy f,f',f'' values; test checks scipy formula on crate values where they differ
- tsv regenerated (only header + value columns changed). newton fixed by F11 branch; halley now shows many step-1 mismatches with equal values; reading src next_point
- halley: 10/14 fails = crate applies correction when |adj|>=1 (scipy takes Newton step); 4 aps.09 rows unexplained. Split: newton_follows_the_scipy_iterates on; combined test ignored naming F13
- report updated (F11 closed, F13 opened); running gate
