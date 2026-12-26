with Ricemath_Roots.Sturm.Types;

private package Ricemath_Roots.Sturm.Poly_Load
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   procedure Clear_Denominators
     (Num, Den : Coefficients;
      P        : out Poly;
      Size     : out Natural;
      Ctx      : in out Context);

   function Load (C : Coefficients; Ctx : in out Context) return Poly;

   function Load_Ints (V : Int128_Array; Ctx : in out Context) return Poly;

   function Square_Free_Of (P : Poly; Ctx : in out Context) return Square_Free;
end Ricemath_Roots.Sturm.Poly_Load;
