with Ricemath_Roots.Sturm.Types;

private package Ricemath_Roots.Sturm.Poly_Ops
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   function Derivative
     (P : Poly; D : Natural; Ctx : in out Context) return Poly;

   function Exact_Div (A, B : Poly; Ctx : in out Context) return Poly;

   procedure Negate (P : in out Poly; Ctx : in out Context);

   function Prem (A, B : Poly; Ctx : in out Context) return Poly;

   procedure Primitive (P : in out Poly; Ctx : in out Context);
end Ricemath_Roots.Sturm.Poly_Ops;
