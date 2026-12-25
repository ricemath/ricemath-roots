with Ada.Numerics.Generic_Elementary_Functions;
with Interfaces;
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
   type Real_Array is array (Natural range <>) of Real;
   type Complex is record
      Re, Im : Real;
   end record;
   type Complex_Array is array (Natural range <>) of Complex;
   subtype Options is Solver.Options;
   subtype Error_Info is Solver.Error_Info;
   --  Count roots, with the positive imaginary part of a pair first.
   type Small_Roots is record
      Count  : Natural := 0;
      Re, Im : Real_Array (0 .. 2) := [others => 0.0];
   end record;
   --  Ok: Small holds the roots (Quadratic_Roots, Cubic_Roots) or Sweeps
   --  holds the number of sweeps (Polynomial_Roots). The other field is 0.
   type Outcome (Status : Status_Kind := Ok) is record
      case Status is
         when Ok =>
            Small  : Small_Roots;
            Sweeps : Interfaces.Unsigned_32;

         when No_Sign_Change .. Iteration_Limit =>
            Error : Error_Info (Status);
      end case;
   end record;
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
