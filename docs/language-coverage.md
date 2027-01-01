# Language coverage of the C header

A language page may leave out a function of `capi/include/ricemath_roots.h`. Each such function has one line
here, for each language that does not offer it. The coverage tests of Android, Kotlin, PHP, Swift and Visual Basic
read the header, and accept a function that the language calls or that has a line in this table.

The shared check uses folder names and short C names below. A name can differ when a language uses overloads, generic types or a precision argument. The earlier rows use full C names for the individual language checks. Functions still to be added are listed in `tools/language_gaps.txt`; that list only gets shorter.

| language | function | reason |
| --- | --- | --- |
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
| Kotlin | `rm_roots_count_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Kotlin | `rm_roots_count_positive_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Kotlin | `rm_roots_count_negative_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Kotlin | `rm_roots_has_multiple_root` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Kotlin | `rm_roots_sign_changes` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Kotlin | `rm_roots_root_bound` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Kotlin | `rm_roots_count_real_roots_rational` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Kotlin | `rm_roots_count_real_roots_in` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Kotlin | `rm_roots_count_real_roots_in_rational` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Kotlin | `rm_roots_isolate_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Kotlin | `rm_roots_refine_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Kotlin | `rm_roots_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Android | `rm_roots_quadratic` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Android | `rm_roots_quadratic_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Android | `rm_roots_cubic` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Android | `rm_roots_cubic_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Android | `rm_roots_polynomial` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Android | `rm_roots_polynomial_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Android | `rm_roots_polynomial_errors` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Android | `rm_roots_polynomial_errors_f32` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Android | `rm_roots_polynomial_work_len` | The roots of a polynomial are not in this language yet: the page covers the scalar solvers only. |
| Android | `rm_roots_count_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Android | `rm_roots_count_positive_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Android | `rm_roots_count_negative_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Android | `rm_roots_has_multiple_root` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Android | `rm_roots_sign_changes` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Android | `rm_roots_root_bound` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Android | `rm_roots_count_real_roots_rational` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Android | `rm_roots_count_real_roots_in` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Android | `rm_roots_count_real_roots_in_rational` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Android | `rm_roots_isolate_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Android | `rm_roots_refine_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Android | `rm_roots_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| PHP | `rm_roots_count_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| PHP | `rm_roots_count_positive_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| PHP | `rm_roots_count_negative_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| PHP | `rm_roots_has_multiple_root` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| PHP | `rm_roots_sign_changes` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| PHP | `rm_roots_root_bound` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| PHP | `rm_roots_count_real_roots_rational` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| PHP | `rm_roots_count_real_roots_in` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| PHP | `rm_roots_count_real_roots_in_rational` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| PHP | `rm_roots_isolate_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| PHP | `rm_roots_refine_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| PHP | `rm_roots_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Swift | `rm_roots_count_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Swift | `rm_roots_count_positive_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Swift | `rm_roots_count_negative_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Swift | `rm_roots_has_multiple_root` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Swift | `rm_roots_sign_changes` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Swift | `rm_roots_root_bound` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Swift | `rm_roots_count_real_roots_rational` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Swift | `rm_roots_count_real_roots_in` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Swift | `rm_roots_count_real_roots_in_rational` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Swift | `rm_roots_isolate_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Swift | `rm_roots_refine_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Swift | `rm_roots_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Visual Basic | `rm_roots_count_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Visual Basic | `rm_roots_count_positive_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Visual Basic | `rm_roots_count_negative_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Visual Basic | `rm_roots_has_multiple_root` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Visual Basic | `rm_roots_sign_changes` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Visual Basic | `rm_roots_root_bound` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Visual Basic | `rm_roots_count_real_roots_rational` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Visual Basic | `rm_roots_count_real_roots_in` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Visual Basic | `rm_roots_count_real_roots_in_rational` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Visual Basic | `rm_roots_isolate_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Visual Basic | `rm_roots_refine_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |
| Visual Basic | `rm_roots_real_roots` | The real root count and isolation functions are not in this language yet: use the C or C# binding. |

| java | `bisect_f32` | The name is bisect, overloaded for float arguments and OptionsF32. |
| java | `bisect_detail_f32` | The name is bisectDetail, overloaded for float arguments and OptionsF32. |
| r | `bisect_f32` | The name is roots_bisect, with single = TRUE. |
| cobol | `bisect_f32` | The name is rm_roots_bisect_f32, called with CALL and the C callback adapter. |
| cobol | `bisect_detail` | The name is rm_roots_bisect_detail, called with CALL and the C callback adapter. |
| cobol | `bisect_detail_f32` | The name is rm_roots_bisect_detail_f32, called with CALL and the C callback adapter. |
| java | `brent_f32` | The name is brent, overloaded for float arguments and OptionsF32. |
| java | `brent_detail_f32` | The name is brentDetail, overloaded for float arguments and OptionsF32. |
| r | `brent_f32` | The name is roots_brent, with single = TRUE. |
| cobol | `brent_f32` | The name is rm_roots_brent_f32, called with CALL and the C callback adapter. |
| cobol | `brent_detail` | The name is rm_roots_brent_detail, called with CALL and the C callback adapter. |
| cobol | `brent_detail_f32` | The name is rm_roots_brent_detail_f32, called with CALL and the C callback adapter. |
| java | `toms748_f32` | The name is toms748, overloaded for float arguments and OptionsF32. |
| java | `toms748_detail_f32` | The name is toms748Detail, overloaded for float arguments and OptionsF32. |
| r | `toms748_f32` | The name is roots_toms748, with single = TRUE. |
| cobol | `toms748_f32` | The name is rm_roots_toms748_f32, called with CALL and the C callback adapter. |
| cobol | `toms748_detail` | The name is rm_roots_toms748_detail, called with CALL and the C callback adapter. |
| cobol | `toms748_detail_f32` | The name is rm_roots_toms748_detail_f32, called with CALL and the C callback adapter. |
| java | `chandrupatla_f32` | The name is chandrupatla, overloaded for float arguments and OptionsF32. |
| java | `chandrupatla_detail_f32` | The name is chandrupatlaDetail, overloaded for float arguments and OptionsF32. |
| r | `chandrupatla_f32` | The name is roots_chandrupatla, with single = TRUE. |
| cobol | `chandrupatla_f32` | The name is rm_roots_chandrupatla_f32, called with CALL and the C callback adapter. |
| cobol | `chandrupatla_detail` | The name is rm_roots_chandrupatla_detail, called with CALL and the C callback adapter. |
| java | `itp_f32` | The name is itp, overloaded for float arguments and OptionsF32. |
| java | `itp_detail_f32` | The name is itpDetail, overloaded for float arguments and OptionsF32. |
| r | `itp_f32` | The name is roots_itp, with single = TRUE. |
| cobol | `itp_f32` | The name is rm_roots_itp_f32, called with CALL and the C callback adapter. |
| cobol | `itp_detail` | The name is rm_roots_itp_detail, called with CALL and the C callback adapter. |
| cobol | `itp_detail_f32` | The name is rm_roots_itp_detail_f32, called with CALL and the C callback adapter. |
| java | `ridders_f32` | The name is ridders, overloaded for float arguments and OptionsF32. |
| java | `ridders_detail_f32` | The name is riddersDetail, overloaded for float arguments and OptionsF32. |
| r | `ridders_f32` | The name is roots_ridders, with single = TRUE. |
| cobol | `ridders_f32` | The name is rm_roots_ridders_f32, called with CALL and the C callback adapter. |
| cobol | `ridders_detail` | The name is rm_roots_ridders_detail, called with CALL and the C callback adapter. |
| cobol | `ridders_detail_f32` | The name is rm_roots_ridders_detail_f32, called with CALL and the C callback adapter. |
| java | `newton_f32` | The name is newton, overloaded for float arguments and OptionsF32. |
| java | `newton_detail_f32` | The name is newtonDetail, overloaded for float arguments and OptionsF32. |
| r | `newton_f32` | The name is roots_newton, with single = TRUE. |
| cobol | `newton_f32` | The name is rm_roots_newton_f32, called with CALL and the C callback adapter. |
| cobol | `newton_detail` | The name is rm_roots_newton_detail, called with CALL and the C callback adapter. |
| cobol | `newton_detail_f32` | The name is rm_roots_newton_detail_f32, called with CALL and the C callback adapter. |
| java | `halley_f32` | The name is halley, overloaded for float arguments and OptionsF32. |
| java | `halley_detail_f32` | The name is halleyDetail, overloaded for float arguments and OptionsF32. |
| r | `halley_f32` | The name is roots_halley, with single = TRUE. |
| cobol | `halley_f32` | The name is rm_roots_halley_f32, called with CALL and the C callback adapter. |
| cobol | `halley_detail` | The name is rm_roots_halley_detail, called with CALL and the C callback adapter. |
| cobol | `halley_detail_f32` | The name is rm_roots_halley_detail_f32, called with CALL and the C callback adapter. |
| java | `expand_bracket_f32` | The name is expandBracket, overloaded for float arguments and OptionsF32. |
| java | `expand_bracket_detail_f32` | The name is expandBracketDetail, overloaded for float arguments and OptionsF32. |
| r | `expand_bracket_f32` | The name is roots_expand_bracket, with single = TRUE. |
| cobol | `expand_bracket_f32` | The name is rm_roots_expand_bracket_f32, called with CALL and the C callback adapter. |
| cobol | `expand_bracket_detail` | The name is rm_roots_expand_bracket_detail, called with CALL and the C callback adapter. |
| java | `quadratic_f32` | The name is quadratic, overloaded for float inputs. |
| r | `quadratic_f32` | The name is roots_quadratic, with single = TRUE. |
| go | `quadratic_f32` | The name is QuadraticRoots[float32], using the generic function. |
| ada | `quadratic_f32` | The name is Float_Polynomial.Quadratic_Roots, the Float generic instance. |
| java | `cubic_f32` | The name is cubic, overloaded for float inputs. |
| r | `cubic_f32` | The name is roots_cubic, with single = TRUE. |
| go | `cubic_f32` | The name is CubicRoots[float32], using the generic function. |
| ada | `cubic_f32` | The name is Float_Polynomial.Cubic_Roots, the Float generic instance. |
| java | `polynomial_f32` | The name is polynomial, overloaded for float inputs. |
| r | `polynomial_f32` | The name is roots_polynomial, with single = TRUE. |
| go | `polynomial_f32` | The name is PolynomialRoots[float32], using the generic function. |
| ada | `polynomial_f32` | The name is Float_Polynomial.Polynomial_Roots, the Float generic instance. |
| java | `polynomial_errors_f32` | The name is polynomialErrors, overloaded for float inputs. |
| r | `polynomial_errors_f32` | The name is roots_polynomial_errors, with single = TRUE. |
| go | `polynomial_errors_f32` | The name is PolynomialRootErrors[float32], using the generic function. |
| ada | `polynomial_errors_f32` | The name is Float_Polynomial.Polynomial_Root_Errors, the Float generic instance. |
| java | `solve_system_f32` | The name is solveSystem, overloaded for float arrays and SystemOptionsF32. |
| go | `solve_system_f32` | The name is SolveSystem[float32], using the generic function. |
| ada | `solve_system_f32` | The name is Float_Systems.Solve_System, the Float generic instance. |
| r | `solve_system_f32` | The name is roots_solve_system, with single = TRUE. |
| java | `solve_system_with_jacobian_f32` | The name is solveSystemWithJacobian, overloaded for float arrays and SystemOptionsF32. |
| go | `solve_system_with_jacobian_f32` | The name is SolveSystemWithJacobian[float32], using the generic function. |
| ada | `solve_system_with_jacobian_f32` | The name is Float_Systems.Solve_System_With_Jacobian, the Float generic instance. |
| r | `solve_system_with_jacobian_f32` | The name is roots_solve_system_with_jacobian, with single = TRUE. |
| go | `options_default_f32` | The name is DefaultOptions[float32], using the generic function. |
| go | `system_options_default_f32` | The name is DefaultSystemOptions[float32], using the generic function. |
| go | `system_work_len` | The name is WorkLen; the binding manages the work memory itself. |
| ada | `system_work_len` | The name is Generic_Systems.Work_Len; the binding manages the work memory itself. |
| ada | `system_options_default` | The name is Generic_Systems.Default_Options. |
| ada | `system_options_default_f32` | The name is Float_Systems.Default_Options, the Float generic instance. |
