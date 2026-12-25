package body Ricemath_Roots.Generic_Polynomial
  with SPARK_Mode => Off
is
   use Core;
   use type Interfaces.Unsigned_64;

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

   function Quadratic_Roots (A, B, C : Real) return Outcome is separate;
end Ricemath_Roots.Generic_Polynomial;
