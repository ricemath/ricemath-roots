package Ricemath_Roots with SPARK_Mode => On is
   --  Enumerations and texts require no floating-point arithmetic.
   Version : constant String := "0.1.0";
   --  Positions plus one match RM_ROOTS_STOP_* in the C API.
   type Stop_Reason is (Exact_Zero, Tolerance, No_Progress);
   type Status_Kind is
     (Ok, No_Sign_Change, Non_Finite_Value, Invalid_Input, Iteration_Limit);
   type Invalid_Reason is
     (Bad_Xtol, Bad_Rtol, Bad_Max_Iter, Bad_Factor, Bad_Expansion,
      Bad_Start, Bad_Bracket);
   function Text (R : Invalid_Reason) return String is
     (case R is
         when Bad_Xtol => "xtol must be finite and at least 0",
         when Bad_Rtol => "rtol must be finite and at least 0",
         when Bad_Max_Iter => "max_iter must be at least 1",
         when Bad_Factor => "factor must be finite and greater than one",
         when Bad_Expansion => "the expanded bracket ends must be finite",
         when Bad_Start => "x0 must be finite and inside the bracket",
         when Bad_Bracket => "the bracket ends must be finite");
end Ricemath_Roots;
with Interfaces;
generic
   type Real is digits <>;
package Ricemath_Roots.Generic_Roots with SPARK_Mode => Off is
   --  Free floating inputs include NaN and infinities, as in Rust.
   type Options is record
      Xtol, Rtol : Real;
      Max_Iter   : Interfaces.Unsigned_32;
   end record;
   type Validation_Result (Valid : Boolean := True) is record
      case Valid is
         when False =>
            Reason : Invalid_Reason;
         when True =>
            null;
      end case;
   end record;
   function Default_Options return Options;
   function Tolerance (O : Options; X : Real) return Real;
   function Converged (O : Options; A, B, X : Real) return Boolean;
   function Validate (O : Options) return Validation_Result;
   type Root_Info is record
      Root, Value, Lo, Hi      : Real;
      Iterations, Evaluations : Interfaces.Unsigned_32;
      Stop                    : Stop_Reason;
   end record;
   type Bracket_Info is record
      Lo, Hi, F_Lo, F_Hi : Real;
      Evaluations       : Interfaces.Unsigned_32;
   end record;
end Ricemath_Roots.Generic_Roots;
package body Ricemath_Roots.Generic_Roots with SPARK_Mode => Off is
   --  Free floating inputs include NaN and infinities, as in Rust.
   use type Interfaces.Unsigned_32;
   function Default_Options return Options is
      Xtol_64 : constant Long_Float := 2.0e-12;
   begin
      return (Real (Xtol_64), 4.0 * Real'Model_Epsilon, 100);
   end Default_Options;
   function Tolerance (O : Options; X : Real) return Real is
     (O.Xtol + O.Rtol * abs X);
   function Converged (O : Options; A, B, X : Real) return Boolean is
     (abs (B - A) <= Tolerance (O, X));
   function Validate (O : Options) return Validation_Result is
     (if not (O.Xtol >= 0.0 and then O.Xtol <= Real'Last) then
         (Valid => False, Reason => Bad_Xtol)
      elsif not (O.Rtol >= 0.0 and then O.Rtol <= Real'Last) then
         (Valid => False, Reason => Bad_Rtol)
      elsif O.Max_Iter = 0 then
         (Valid => False, Reason => Bad_Max_Iter)
      else (Valid => True));
end Ricemath_Roots.Generic_Roots;
with Ricemath_Roots.Generic_Roots;
--  Instance accepts free floating inputs, including NaN and infinities.
package Ricemath_Roots.Long_Float_Roots with SPARK_Mode => Off is new
  Ricemath_Roots.Generic_Roots (Long_Float);
with Ricemath_Roots.Generic_Roots;
--  Instance accepts free floating inputs, including NaN and infinities.
package Ricemath_Roots.Float_Roots with SPARK_Mode => Off is new
  Ricemath_Roots.Generic_Roots (Float);
