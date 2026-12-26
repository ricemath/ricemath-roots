with Ricemath_Roots.Sturm.Types;
with Ricemath_Roots.Sturm.Arith;
with Ricemath_Roots.Sturm.Poly_Load;
with Ricemath_Roots.Sturm.Poly_More;
with Ricemath_Roots.Sturm.Seq;
with Ricemath_Roots.Sturm.Seq_In;

package body Ricemath_Roots.Sturm.Counting
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   use Ricemath_Roots.Sturm.Arith;
   use Ricemath_Roots.Sturm.Poly_Load;
   use Ricemath_Roots.Sturm.Poly_More;
   use Ricemath_Roots.Sturm.Seq;
   use Ricemath_Roots.Sturm.Seq_In;
   procedure Count_Negative_Roots (C : Coefficients; Result : out Outcome) is
      Ctx  : Context;
      P    : constant Poly := Load (C, Ctx);
      Seq  : Sequence;
      Size : Positive := 1;
      N    : Natural := 0;
   begin
      if Ctx.Status = Ok then
         Build (P, Seq, Size, Ctx);
         N :=
           Count_Between (Seq, Size, (Neg_Inf, 0, 1), (Rational, 0, 1), Ctx);
         if Ctx.Status = Ok and then Seq (0) (0) = 0 and then N > 0 then
            N := N - 1;
         end if;
      end if;
      Finish (Ctx, N, Result);
   end Count_Negative_Roots;

   procedure Count_Positive_Roots (C : Coefficients; Result : out Outcome) is
      Ctx  : Context;
      P    : constant Poly := Load (C, Ctx);
      Seq  : Sequence;
      Size : Positive := 1;
      N    : Natural := 0;
   begin
      if Ctx.Status = Ok then
         Build (P, Seq, Size, Ctx);
         N :=
           Count_Between (Seq, Size, (Rational, 0, 1), (Pos_Inf, 0, 1), Ctx);
      end if;
      Finish (Ctx, N, Result);
   end Count_Positive_Roots;

   procedure Count_Real_Roots (C : Coefficients; Result : out Outcome) is
      Ctx : Context;
      P   : constant Poly := Load (C, Ctx);
      N   : Natural := 0;
   begin
      if Ctx.Status = Ok then
         N := Count_All (P, Ctx);
      end if;
      Finish (Ctx, N, Result);
   end Count_Real_Roots;

   procedure Count_Real_Roots_In
     (C                          : Coefficients;
      A_Num, A_Den, B_Num, B_Den : Long_Long_Integer;
      Result                     : out Outcome)
   is
      Ctx : Context;
      P   : constant Poly := Load (C, Ctx);
      N   : Natural := 0;
   begin
      if Ctx.Status = Ok then
         N := Count_In (P, A_Num, A_Den, B_Num, B_Den, Ctx);
      end if;
      Finish (Ctx, N, Result);
   end Count_Real_Roots_In;

   procedure Count_Real_Roots_In_Rational
     (Num, Den                   : Coefficients;
      A_Num, A_Den, B_Num, B_Den : Long_Long_Integer;
      Result                     : out Outcome)
   is
      Ctx  : Context;
      V    : Poly;
      Size : Natural;
      N    : Natural := 0;
   begin
      Clear_Denominators (Num, Den, V, Size, Ctx);
      if Ctx.Status = Ok then
         V := Load_Ints (Int128_Array (V (0 .. Size - 1)), Ctx);
      end if;
      if Ctx.Status = Ok then
         N := Count_In (V, A_Num, A_Den, B_Num, B_Den, Ctx);
      end if;
      Finish (Ctx, N, Result);
   end Count_Real_Roots_In_Rational;

   procedure Count_Real_Roots_Rational
     (Num, Den : Coefficients; Result : out Outcome)
   is
      Ctx  : Context;
      V    : Poly;
      Size : Natural;
      N    : Natural := 0;
   begin
      Clear_Denominators (Num, Den, V, Size, Ctx);
      if Ctx.Status = Ok then
         V := Load_Ints (Int128_Array (V (0 .. Size - 1)), Ctx);
      end if;
      if Ctx.Status = Ok then
         N := Count_All (V, Ctx);
      end if;
      Finish (Ctx, N, Result);
   end Count_Real_Roots_Rational;
end Ricemath_Roots.Sturm.Counting;
