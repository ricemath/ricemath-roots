with Ricemath_Roots.Sturm.Types;
with Ricemath_Roots.Sturm.Arith;
with Ricemath_Roots.Sturm.Poly_Ops;
with Ricemath_Roots.Sturm.Poly_Load;

package body Ricemath_Roots.Sturm.Seq
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   use Ricemath_Roots.Sturm.Arith;
   use Ricemath_Roots.Sturm.Poly_Ops;
   use Ricemath_Roots.Sturm.Poly_Load;
   procedure Build
     (C : Poly; Seq : out Sequence; Size : out Positive; Ctx : in out Context)
   is
      Sf   : constant Square_Free := Square_Free_Of (C, Ctx);
      Prev : Poly := Zero;
      Cur  : Poly := Sf.Part;
      Next : Poly;
      Done : Boolean := Ctx.Status /= Ok;
   begin
      Seq := [others => Zero];
      Size := 1;
      for K in Index loop
         if not Done then
            Seq (K) := Cur;
            Size := K + 1;
            if K = 0 then
               Done := Sf.Degree = 0;
               Next := Derivative (Sf.Part, Sf.Degree, Ctx);
               Primitive (Next, Ctx);
            else
               Next := Prem (Prev, Cur, Ctx);
               Done := Degree_Of (Next) < 0;
               Negate (Next, Ctx);
            end if;
            Done := Done or else Ctx.Status /= Ok;
            Prev := Cur;
            Cur := Next;
         end if;
      end loop;
   end Build;

   function Count_All (C : Poly; Ctx : in out Context) return Natural is
      Seq  : Sequence;
      Size : Positive;
   begin
      Build (C, Seq, Size, Ctx);
      return Count_Between (Seq, Size, (Neg_Inf, 0, 1), (Pos_Inf, 0, 1), Ctx);
   end Count_All;

   function Count_Between
     (Seq : Sequence; Size : Positive; A, B : Pt; Ctx : in out Context)
      return Natural
   is
      Va : constant Natural := Variations (Seq, Size, A, Ctx);
      Vb : constant Natural := Variations (Seq, Size, B, Ctx);
   begin
      return (if Va > Vb then Va - Vb else 0);
   end Count_Between;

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

   function Make_Pt (P : Int128; S : Natural; Ctx : in out Context) return Pt
   is
      R : Pt := (Rational, 0, 1);
   begin
      if S > 100 then
         Overflowed (Ctx);
      else
         R := (Rational, P, 2**S);
      end if;
      return R;
   end Make_Pt;

   function Rat (N, D : Long_Long_Integer; Ctx : in out Context) return Pt is
      R : Pt := (Rational, 0, 1);
   begin
      if D = 0 then
         Bad (Ctx, Zero_Denominator);
      else
         R := (Rational, Int128 (N), Int128 (D));
         if D < 0 then
            R := (Rational, -Int128 (N), -Int128 (D));
         end if;
      end if;
      return R;
   end Rat;

   function Sign_At (P : Poly; X : Pt; Ctx : in out Context) return Integer is
      D   : constant Natural := Natural'Max (Degree_Of (P), 0);
      Acc : Int128 := P (D);
      Qp  : Int128 := 1;
      R   : Integer;
   begin
      case X.Kind is
         when Pos_Inf  =>
            R := Sign (P (D));

         when Neg_Inf  =>
            R := Sign (P (D)) * (if D mod 2 = 0 then 1 else -1);

         when Rational =>
            for K in reverse 0 .. D - 1 loop
               Qp := Mul (Qp, X.Den, Ctx);
               Acc := Add (Mul (Acc, X.Num, Ctx), Mul (P (K), Qp, Ctx), Ctx);
            end loop;
            R := Sign (Acc);
      end case;
      return R;
   end Sign_At;

   function Variations
     (Seq : Sequence; Size : Positive; X : Pt; Ctx : in out Context)
      return Natural
   is
      Last : Integer := 0;
      V    : Natural := 0;
      S    : Integer;
   begin
      for K in 0 .. Size - 1 loop
         S := Sign_At (Seq (K), X, Ctx);
         if S /= 0 then
            if Last /= 0 and then S /= Last then
               V := V + 1;
            end if;
            Last := S;
         end if;
      end loop;
      return V;
   end Variations;
end Ricemath_Roots.Sturm.Seq;
