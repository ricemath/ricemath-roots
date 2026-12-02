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
   begin
      if not (O.Xtol >= 0.0 and then O.Xtol <= Real'Last) then
         return (Valid => False, Reason => Bad_Xtol);
      elsif not (O.Rtol >= 0.0 and then O.Rtol <= Real'Last) then
         return (Valid => False, Reason => Bad_Rtol);
      elsif O.Max_Iter = 0 then
         return (Valid => False, Reason => Bad_Max_Iter);
      else
         return (Valid => True);
      end if;
   end Validate;
end Ricemath_Roots.Generic_Roots;
