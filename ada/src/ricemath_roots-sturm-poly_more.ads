with Ricemath_Roots.Sturm.Types;

private package Ricemath_Roots.Sturm.Poly_More
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   procedure Clear_Denominators
     (Num, Den : Coefficients;
      P        : out Poly;
      Size     : out Natural;
      Ctx      : in out Context);

   function Exact_Div (A, B : Poly; Ctx : in out Context) return Poly;
end Ricemath_Roots.Sturm.Poly_More;
