with Interfaces;
with Ricemath_Roots.Generic_Polynomial_Core;
with Ricemath_Roots.Generic_Roots;

generic
   type Real is digits <>;
   with package Solver is new Ricemath_Roots.Generic_Roots (Real);
package Ricemath_Roots.Generic_Polynomial with SPARK_Mode => Off is
   --  All roots of a polynomial with real coefficients, real or complex.
   --  Free floating inputs include NaN and infinities, as in Rust.
   --  Coefficients of Polynomial_Roots: constant term first (ascending
   --  powers). Quadratic_Roots and Cubic_Roots use the usual names, with
   --  A the leading coefficient. Roots have the unit of x.
   package Core is new Ricemath_Roots.Generic_Polynomial_Core (Real, Solver);
   subtype Real_Array is Core.Real_Array;
   subtype Complex is Core.Complex;
   subtype Complex_Array is Core.Complex_Array;
   subtype Options is Solver.Options;
   subtype Error_Info is Solver.Error_Info;
   subtype Small_Roots is Core.Small_Roots;
   subtype Outcome is Core.Outcome;
   --  Two roots of A x^2 + B x + C without cancellation. Real roots come in
   --  ascending order. Error: Invalid_Input (not finite, A = 0, A lost).
   function Quadratic_Roots (A, B, C : Real) return Outcome;
   --  Three roots of A x^3 + B x^2 + C x + D: the real root first.
   --  Error: Invalid_Input, or an error of Brent.
   function Cubic_Roots (A, B, C, D : Real) return Outcome;
   --  Length of the Work array for a polynomial of the given degree.
   function Polynomial_Roots_Work_Len (Degree : Positive) return Positive
   is (3 * (Degree + 1));
   --  Aberth-Ehrlich iteration. Coefficients (at least 2, all finite, last
   --  not 0), Roots with Coefficients'Length - 1 elements, Work with at least
   --  Polynomial_Roots_Work_Len elements. Only O.Max_Iter is read. Roots at
   --  0 come last. Errors: Invalid_Input, Iteration_Limit.
   procedure Polynomial_Roots
     (Coefficients : Real_Array;
      Roots        : in out Complex_Array;
      Work         : in out Real_Array;
      O            : Options := Solver.Default_Options;
      Result       : out Outcome);
   --  Bound n |p / p'| of the distance of each root to the nearest true
   --  root. Error: Invalid_Input for a wrong length or bad coefficients.
   procedure Polynomial_Root_Errors
     (Coefficients : Real_Array;
      Roots        : Complex_Array;
      Errors       : out Real_Array;
      Result       : out Outcome);
end Ricemath_Roots.Generic_Polynomial;
