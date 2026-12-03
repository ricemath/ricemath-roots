% mh:ignore_style -- The documented example.m entry point requires this script name.
% EXAMPLE Solve a bracketed equation and inspect an error.
% Run after adding matlab/ and the built MEX directory to the path.
% Copyright (c) 2026 Kevin J. Rice
f = @(x) x.^2 - 2;
r = ricemath.roots.bisect(f, 0, 2);
fprintf('bisect: root=%.12g evaluations=%d stop=%s\n', r.root, r.evaluations, r.stop);
r = ricemath.roots.brent(f, 0, 2);
fprintf('brent: root=%.12g evaluations=%d stop=%s\n', r.root, r.evaluations, r.stop);
r = ricemath.roots.newton(@(x) deal(x.^2 - 2, 2 * x), 0, 2, 1);
fprintf('newton: root=%.12g evaluations=%d stop=%s\n', r.root, r.evaluations, r.stop);
b = ricemath.roots.expand_bracket(f, 0, 1, 2, 8);
fprintf('expand_bracket: lo=%.12g hi=%.12g evaluations=%d\n', b.lo, b.hi, b.evaluations);
[r, err] = ricemath.roots.brent(@(x) x.^2 + 1, -1, 1);
fprintf('brent: status=%d (%s) f(lo)=%.12g f(hi)=%.12g\n', ...
        err.status, err.status_name, err.f_lo, err.f_hi);
