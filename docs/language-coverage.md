# Language coverage of the C header

A language page may leave out a function of `capi/include/ricemath_roots.h`. Each such function has one line
here, for each language that does not offer it. The coverage tests of Kotlin, PHP, Swift and Visual Basic
read the header, and accept a function that the language calls or that has a line in this table.

A task that adds a function to the C header adds a line here for each language that does not offer it.

| Language | C function | Reason |
| --- | --- | --- |
| Kotlin | `rm_roots_system_work_len` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Kotlin | `rm_roots_system_options_default` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Kotlin | `rm_roots_system_options_default_f32` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Kotlin | `rm_roots_solve_system` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Kotlin | `rm_roots_solve_system_f32` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Kotlin | `rm_roots_solve_system_with_jacobian` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Kotlin | `rm_roots_solve_system_with_jacobian_f32` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_system_work_len` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_system_options_default` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_system_options_default_f32` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_solve_system` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_solve_system_f32` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_solve_system_with_jacobian` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_solve_system_with_jacobian_f32` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_system_work_len` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_system_options_default` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_system_options_default_f32` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_solve_system` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_solve_system_f32` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_solve_system_with_jacobian` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_solve_system_with_jacobian_f32` | The systems of equations are not in this language yet: the page covers the scalar solvers only. |
| PHP | `rm_roots_system_options_default` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_system_options_default_f32` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_solve_system` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_solve_system_f32` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_solve_system_with_jacobian` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_solve_system_with_jacobian_f32` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_bisect` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_bisect_f32` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_brent` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_brent_f32` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_toms748` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_toms748_f32` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_chandrupatla` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_chandrupatla_f32` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_itp` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_itp_f32` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_ridders` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_ridders_f32` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_newton` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_newton_f32` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_halley` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_halley_f32` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_expand_bracket` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| PHP | `rm_roots_expand_bracket_f32` | No call of its own: the PHP method of the same name uses the _detail entry, which gives more error data. |
| Kotlin | `rm_roots_quadratic` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Kotlin | `rm_roots_quadratic_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Kotlin | `rm_roots_cubic` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Kotlin | `rm_roots_cubic_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Kotlin | `rm_roots_polynomial` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Kotlin | `rm_roots_polynomial_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Kotlin | `rm_roots_polynomial_errors` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Kotlin | `rm_roots_polynomial_errors_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Kotlin | `rm_roots_polynomial_work_len` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| PHP | `rm_roots_quadratic` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| PHP | `rm_roots_quadratic_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| PHP | `rm_roots_cubic` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| PHP | `rm_roots_cubic_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| PHP | `rm_roots_polynomial` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| PHP | `rm_roots_polynomial_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| PHP | `rm_roots_polynomial_errors` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| PHP | `rm_roots_polynomial_errors_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| PHP | `rm_roots_polynomial_work_len` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_quadratic` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_quadratic_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_cubic` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_cubic_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_polynomial` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_polynomial_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_polynomial_errors` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_polynomial_errors_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Swift | `rm_roots_polynomial_work_len` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_quadratic` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_quadratic_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_cubic` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_cubic_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_polynomial` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_polynomial_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_polynomial_errors` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_polynomial_errors_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Visual Basic | `rm_roots_polynomial_work_len` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
