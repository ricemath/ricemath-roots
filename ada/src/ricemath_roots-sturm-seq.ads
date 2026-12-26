with Ricemath_Roots.Sturm.Types;

private package Ricemath_Roots.Sturm.Seq
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   procedure Build
     (C : Poly; Seq : out Sequence; Size : out Positive; Ctx : in out Context);

   function Count_All (C : Poly; Ctx : in out Context) return Natural;

   function Count_Between
     (Seq : Sequence; Size : Positive; A, B : Pt; Ctx : in out Context)
      return Natural;

   function Count_In
     (C                          : Poly;
      A_Num, A_Den, B_Num, B_Den : Long_Long_Integer;
      Ctx                        : in out Context) return Natural;

   function Make_Pt (P : Int128; S : Natural; Ctx : in out Context) return Pt;

   function Rat (N, D : Long_Long_Integer; Ctx : in out Context) return Pt;

   function Sign_At (P : Poly; X : Pt; Ctx : in out Context) return Integer;

   function Variations
     (Seq : Sequence; Size : Positive; X : Pt; Ctx : in out Context)
      return Natural;
end Ricemath_Roots.Sturm.Seq;
