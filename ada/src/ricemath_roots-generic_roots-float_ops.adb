with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Roots.Generic_Roots.Float_Ops
  with SPARK_Mode => Off
is
   --  Attributes are exact; GNAT Sqrt maps to correctly rounded square root.
   --  These operations give the bits of the libm functions used by Rust.
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Sqrt (X : Real) return Real
   is (Math.Sqrt (X));
   function Midpoint (A, B : Real) return Real is
      M : constant Real := (A + B) * 0.5;
   begin
      return (if Is_Finite (M) then M else A * 0.5 + B * 0.5);
   end Midpoint;
   function Next_Up (X : Real) return Real is
      Step : constant Real :=
        Real'Scaling (1.0, Real'Machine_Emin - Real'Machine_Mantissa);
   begin
      if Is_NaN (X) or else X > Real'Last then
         return X;
      elsif X = 0.0 then
         return Step;
      elsif X = Real'Last then
         return X * 2.0;
      elsif X < -Real'Last then
         return -Real'Last;
      else
         return Real'Succ (X);
      end if;
   end Next_Up;
end Ricemath_Roots.Generic_Roots.Float_Ops;
