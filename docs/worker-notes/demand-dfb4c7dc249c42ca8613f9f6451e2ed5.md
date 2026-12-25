Plan: run gate, find failures from merge (Ada gnatcheck subunits), fix. Fri Dec 25 12:06:40 PM UTC 2026
- 2026-12-25T12:08:03Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:09:04Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:10:04Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:11:05Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:12:06Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:13:06Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:14:07Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:15:08Z launcher: no commit for 60 s; 515 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:16:09Z launcher: no commit for 60 s; 576 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:17:10Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:18:10Z launcher: no commit for 60 s; 697 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:19:11Z launcher: no commit for 60 s; 758 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:20:11Z launcher: no commit for 60 s; 818 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:21:12Z launcher: no commit for 60 s; 879 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:22:13Z launcher: no commit for 60 s; 939 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:23:13Z launcher: no commit for 60 s; 1000 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:24:14Z launcher: no commit for 60 s; 1061 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:25:15Z launcher: no commit for 60 s; 1121 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
- 2026-12-25T12:26:15Z launcher: no commit for 60 s; 1182 s elapsed. Files changed so far: docs/worker-notes/demand-dfb4c7dc249c42ca8613f9f6451e2ed5.md.
gate fails: Ada body line 13 too long + Metrics_LSLOC exempt pragma; owner says split into subunits, no exemption
split body into 21 subunits via script; next: remove exempt pragmas, fix improper returns, run gprbuild+gnatcheck+gnatformat
committed split; gnatcheck still LSLOC 124 on parent; moving Default_Options, Solve_System* to subunits, dropping fwd decls
LSLOC parent 100: nesting stubs (Check,Direction>Factor>Pivot/Reflect,Newton_Step,Dogleg>Segment,Accept_Step,Set_Scales into Solve subunit tree)
style needs spec before each stub + alphabetical order; restructuring tree: Solve{Check,Eval,Finish,Round{Direction{Factor{Pivot,Reflect},Newton_Step},Refresh{Column},Steps{Accept_Step,Dogleg{Segment},Trial}},Set_Scales}
files renamed into tree; fixing parent body decl/order
gprbuild clean; running gnatcheck then gate
