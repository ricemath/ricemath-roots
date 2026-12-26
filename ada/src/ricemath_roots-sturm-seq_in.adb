with Ricemath_Roots.Sturm.Arith;
with Ricemath_Roots.Sturm.Seq;

package body Ricemath_Roots.Sturm.Seq_In
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Arith;
   use Ricemath_Roots.Sturm.Seq;
   function Count_All (C : Poly; Ctx : in out Context) return Natural is
      Seq  : Sequence;
      Size : Positive;
   begin
      Build (C, Seq, Size, Ctx);
      return Count_Between (Seq, Size, (Neg_Inf, 0, 1), (Pos_Inf, 0, 1), Ctx);
   end Count_All;

   function Count_In
     (C                          : Poly;
      A_Num, A_Den, B_Num, B_Den : Long_Long_Integer;
      Ctx                        : in out Context) return Natural
   is
      A    : constant Pt := Rat (A_Num, A_Den, Ctx);
      B    : constant Pt := Rat (B_Num, B_Den, Ctx);
      Seq  : Sequence;
      Size : Positive;
      N    : Natural := 0;
   begin
      if Ctx.Status = Ok
        and then Mul (A.Num, B.Den, Ctx) >= Mul (B.Num, A.Den, Ctx)
      then
         Bad (Ctx, A_Not_Below_B);
      end if;
      if Ctx.Status = Ok then
         Build (C, Seq, Size, Ctx);
         N := Count_Between (Seq, Size, A, B, Ctx);
      end if;
      return N;
   end Count_In;
end Ricemath_Roots.Sturm.Seq_In;
