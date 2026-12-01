Goal: cut batch row from 586 added lines to <= 400 (post-check bloat finding), keeping behaviour, tests and gate green.
Done: lane state as Option<[T; 6]>, shared iteration counter, kernels take &Options, compact tests. 479 lines.
Failed: 400 not reached; cargo by full path needs approval, used tools/gate.sh instead. Gate green.
Last: question for the owner filed in NEEDS_OWNER.json (line budget).
