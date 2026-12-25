Plan: add solve_system then solve_system_with_jacobian to matlab/ (wrapper+test), then coverage test, pages, CHANGELOG. Keep gate green.
Step: generator needs system shape; C system callback; MATLAB wrappers; tests. Octave present.
turn ~13: writing generator system shape, C callback, MATLAB wrapper now
turn 16: generator+C done, regenerated; next MATLAB wrappers + test
turn 19: call_system.m written; next wrappers, test, gate
turn 24: MEX built, running octave test_system
