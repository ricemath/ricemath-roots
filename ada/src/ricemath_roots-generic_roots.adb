with Ricemath_Roots.Generic_Roots.Float_Ops;
with Ricemath_Roots.Libm_Log2;

package body Ricemath_Roots.Generic_Roots
  with SPARK_Mode => Off
is
   --  Free floating inputs include NaN and infinities, as in Rust.
   package Ops is new Ricemath_Roots.Generic_Roots.Float_Ops;
   generic
      with procedure F (X : Real; Value, D1, D2 : out Real);
   function Newton_Loop (A, B, X0 : Real; O : Options) return Root_Outcome;
   type Quad is array (Natural range 0 .. 3) of Real;
   function Inverse_Cubic (Px, Py : Quad) return Real;
   function Quadratic_Root
     (Lx, Ly, Hx, Hy, Dx, Dy : Real; Steps : Positive) return Real;
   function Secant_Root (Lx, Ly, Hx, Hy : Real) return Real;
   generic
      with function F (X : Real) return Real;
   procedure Start
     (A, B   : Real;
      O      : Options;
      State  : out Bracket_Info;
      Done   : out Boolean;
      Result : out Root_Outcome);
   --  Base 2 logarithm with the bits of libm: Log2f up to 6 digits.
   function Log2_T (X : Real) return Real
   is (if Real'Digits <= 6
       then Real (Libm_Log2.Log2f (Interfaces.IEEE_Float_32 (X)))
       else Real (Libm_Log2.Log2 (Interfaces.IEEE_Float_64 (X))));
   function Bisect
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   function Brent
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   function Chandrupatla
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   function Default_Options return Options is
      Xtol_64 : constant Long_Float := 2.0e-12;
   begin
      return (Real (Xtol_64), 4.0 * Real'Model_Epsilon, 100);
   end Default_Options;
   function Expand_Bracket
     (A, B, Factor : Real; Max_Steps : Interfaces.Unsigned_32)
      return Bracket_Outcome
   is separate;
   function Halley
     (A, B, X0 : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   function Inverse_Cubic (Px, Py : Quad) return Real is separate;
   function ITP
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   function Newton
     (A, B, X0 : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   function Newton_Loop (A, B, X0 : Real; O : Options) return Root_Outcome
   is separate;
   function Quadratic_Root
     (Lx, Ly, Hx, Hy, Dx, Dy : Real; Steps : Positive) return Real
   is separate;
   function Ridders
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   function Secant_Root (Lx, Ly, Hx, Hy : Real) return Real is separate;
   procedure Start
     (A, B   : Real;
      O      : Options;
      State  : out Bracket_Info;
      Done   : out Boolean;
      Result : out Root_Outcome)
   is separate;
   function TOMS748
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   function Tolerance (O : Options; X : Real) return Real
   is (O.Xtol + O.Rtol * abs X);
   function Converged (O : Options; A, B, X : Real) return Boolean
   is (abs (B - A) <= Tolerance (O, X));
   function Validate (O : Options) return Validation_Result
   is (if not (O.Xtol >= 0.0 and then O.Xtol <= Real'Last)
       then (Valid => False, Reason => Bad_Xtol)
       elsif not (O.Rtol >= 0.0 and then O.Rtol <= Real'Last)
       then (Valid => False, Reason => Bad_Rtol)
       elsif O.Max_Iter = 0
       then (Valid => False, Reason => Bad_Max_Iter)
       else (Valid => True));
end Ricemath_Roots.Generic_Roots;
