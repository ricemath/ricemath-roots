with Ricemath_Roots.Sturm.Types;

private package Ricemath_Roots.Sturm.Seq
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   procedure Build
     (C : Poly; Seq : out Sequence; Size : out Positive; Ctx : in out Context);

   function Make_Pt (P : Int128; S : Natural; Ctx : in out Context) return Pt;

   function Rat (N, D : Long_Long_Integer; Ctx : in out Context) return Pt;

   function Sign_At (P : Poly; X : Pt; Ctx : in out Context) return Integer;
end Ricemath_Roots.Sturm.Seq;
