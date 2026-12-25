package body Ricemath_Roots.Generic_Polynomial
  with SPARK_Mode => Off
is
   use Core;
   function Polish (X0, B, C, D : Real) return Real;
   --  Error of a product: P is the rounded product A * B.
   function Product_Error (A, B, P : Real) return Real;
   function Refine (C : Real_Array; Z0 : Complex) return Complex;

   function Cubic_Roots (A, B, C, D : Real) return Outcome is separate;

   procedure Polynomial_Root_Errors
     (Coefficients : Real_Array;
      Roots        : Complex_Array;
      Errors       : out Real_Array;
      Result       : out Outcome)
   is separate;

   procedure Polynomial_Roots
     (Coefficients : Real_Array;
      Roots        : in out Complex_Array;
      Work         : in out Real_Array;
      O            : Options := Solver.Default_Options;
      Result       : out Outcome)
   is separate;

   function Product_Error (A, B, P : Real) return Real is separate;

   function Quadratic_Roots (A, B, C : Real) return Outcome is separate;
   function Polish (X0, B, C, D : Real) return Real is separate;

   function Refine (C : Real_Array; Z0 : Complex) return Complex is separate;

end Ricemath_Roots.Generic_Polynomial;
