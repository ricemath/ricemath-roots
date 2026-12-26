with Ricemath_Roots.Sturm.Types;

private package Ricemath_Roots.Sturm.Refine
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   function Horner
     (C : Float_Poly; D : Natural; X : Long_Float) return Long_Float;

   function Refine_One
     (F   : Float_Poly;

   procedure Refine
     (C         : Coefficients;
end Ricemath_Roots.Sturm.Refine;
