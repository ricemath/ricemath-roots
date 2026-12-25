with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Roots.Generic_Polynomial
  with SPARK_Mode => Off
is
   use type Interfaces.Unsigned_64;
   --  Free floating inputs include NaN and infinities, as in Rust.
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Split_Factor : constant Real :=
     Real'Scaling (1.0, (Real'Machine_Mantissa + 1) / 2) + 1.0;
   function Is_Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);
   function Add (A, B : Complex) return Complex
   is ((A.Re + B.Re, A.Im + B.Im));
   function Sub (A, B : Complex) return Complex
   is ((A.Re - B.Re, A.Im - B.Im));

   function Mul (A, B : Complex) return Complex;
   function Div (A, D : Complex) return Complex;
   function Cabs (A : Complex) return Real;
   function Conj (A : Complex) return Complex
   is ((A.Re, -A.Im));
   function Is_Zero (A : Complex) return Boolean
   is (A.Re = 0.0 and then A.Im = 0.0);
   function Is_Finite_C (A : Complex) return Boolean
   is (Is_Finite (A.Re) and then Is_Finite (A.Im));
   function Fail (Reason : Invalid_Reason) return Outcome;
   function Fail (E : Error_Info) return Outcome;
   function Hull_Index (T : Real; Limit : Natural) return Natural;
   --  Value, derivative and error-bound sum of a polynomial at Z (Horner).
   procedure Horner
     (C   : Real_Array;
      Rev : Boolean;
      Z   : Complex;
      P   : out Complex;
      Dp  : out Complex;
      B   : out Real);
   --  The Newton ratio p / p' and whether |p| is at or below the bound.
   procedure Newton_Ratio
     (C : Real_Array; Z : Complex; Ratio : out Complex; Ok : out Boolean);
   function Polish (X0, B, C, D : Real) return Real;
   function Refine (C : Real_Array; Z0 : Complex) return Complex;
   --  Error of a product: P is the rounded product A * B.
   function Product_Error (A, B, P : Real) return Real;
   procedure Aberth_Step (Z : in out Complex_Array; K : Natural; Nk : Complex);
   procedure Snap_Real
     (C : Real_Array; Z : in out Complex_Array; Flags : in out Real_Array);
   procedure Start_Values
     (C    : Real_Array;
      Z    : in out Complex_Array;
      Lnv  : in out Real_Array;
      Hull : in out Real_Array);
   procedure Sweeps
     (C        : Real_Array;
      Z        : in out Complex_Array;
      Flags    : in out Real_Array;
      Max_Iter : Interfaces.Unsigned_32;
      Result   : out Outcome);
   function Valid_Polynomial (C : Real_Array) return Boolean;
   procedure Solve_Nonzero
     (C        : Real_Array;
      Roots    : in out Complex_Array;
      Work     : in out Real_Array;
      Max_Iter : Interfaces.Unsigned_32;
      Result   : in out Outcome);
   function Upper_Hull
     (C : Real_Array; Lnv, Hull : in out Real_Array) return Natural;

   procedure Aberth_Step (Z : in out Complex_Array; K : Natural; Nk : Complex)
   is separate;

   function Cabs (A : Complex) return Real is separate;

   function Cubic_Roots (A, B, C, D : Real) return Outcome is separate;

   function Div (A, D : Complex) return Complex is separate;

   function Fail (E : Error_Info) return Outcome is separate;

   function Fail (Reason : Invalid_Reason) return Outcome
   is (Fail (Error_Info'(Invalid_Input, Reason)));

   procedure Horner
     (C   : Real_Array;
      Rev : Boolean;
      Z   : Complex;
      P   : out Complex;
      Dp  : out Complex;
      B   : out Real)
   is separate;

   function Hull_Index (T : Real; Limit : Natural) return Natural is separate;

   function Mul (A, B : Complex) return Complex
   is ((A.Re * B.Re - A.Im * B.Im, A.Re * B.Im + A.Im * B.Re));

   procedure Newton_Ratio
     (C : Real_Array; Z : Complex; Ratio : out Complex; Ok : out Boolean)
   is separate;

   function Polish (X0, B, C, D : Real) return Real is separate;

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

   function Refine (C : Real_Array; Z0 : Complex) return Complex is separate;

   procedure Snap_Real
     (C : Real_Array; Z : in out Complex_Array; Flags : in out Real_Array)
   is separate;

   procedure Solve_Nonzero
     (C        : Real_Array;
      Roots    : in out Complex_Array;
      Work     : in out Real_Array;
      Max_Iter : Interfaces.Unsigned_32;
      Result   : in out Outcome)
   is separate;

   procedure Start_Values
     (C    : Real_Array;
      Z    : in out Complex_Array;
      Lnv  : in out Real_Array;
      Hull : in out Real_Array)
   is separate;

   procedure Sweeps
     (C        : Real_Array;
      Z        : in out Complex_Array;
      Flags    : in out Real_Array;
      Max_Iter : Interfaces.Unsigned_32;
      Result   : out Outcome)
   is separate;

   function Upper_Hull
     (C : Real_Array; Lnv, Hull : in out Real_Array) return Natural
   is separate;
   function Valid_Polynomial (C : Real_Array) return Boolean is separate;
end Ricemath_Roots.Generic_Polynomial;
