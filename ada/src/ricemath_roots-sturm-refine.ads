with Ricemath_Roots.Sturm.Types;

private package Ricemath_Roots.Sturm.Refine
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   function Horner
     (C : Float_Poly; D : Natural; X : Long_Float) return Long_Float;

   function Refine_One
     (F   : Float_Poly;
      D   : Natural;
      Iv  : Interval;
      Tol : Long_Float;
      Ctx : in out Context) return Refined_Root;

   procedure Refine
     (C         : Coefficients;
      Intervals : Interval_Array;
      Tolerance : Long_Float;
      Roots     : out Refined_Array;
      Result    : out Outcome);
end Ricemath_Roots.Sturm.Refine;
