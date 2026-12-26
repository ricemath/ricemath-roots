with Ricemath_Roots.Sturm.Types;
with Ricemath_Roots.Sturm.Arith;

package body Ricemath_Roots.Sturm.Poly_Ops
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   use Ricemath_Roots.Sturm.Arith;
   function Derivative
     (P : Poly; D : Natural; Ctx : in out Context) return Poly
   is
      Q : Poly := Zero;
   begin
      for K in 1 .. D loop
         Q (K - 1) := Mul (P (K), Int128 (K), Ctx);
      end loop;
      return Q;
   end Derivative;

   function Exact_Div (A, B : Poly; Ctx : in out Context) return Poly is
      N : constant Integer := Degree_Of (A);
      M : constant Integer := Degree_Of (B);
      R : Poly := A;
      Q : Poly := Zero;
      F : Int128;
   begin
      if N < 0 or else M < 0 then
         Bad (Ctx, Zero_Polynomial);
      else
         for I in reverse M .. N loop
            if Ctx.Status = Ok and then R (I) /= 0 then
               if R (I) rem B (M) /= 0 then
                  Overflowed (Ctx);
               else
                  F := R (I) / B (M);
                  Q (I - M) := F;
                  for J in 0 .. M loop
                     R (I - M + J) :=
                       Sub (R (I - M + J), Mul (F, B (J), Ctx), Ctx);
                  end loop;
               end if;
            end if;
         end loop;
      end if;
      return Q;
   end Exact_Div;

   procedure Negate (P : in out Poly; Ctx : in out Context) is
   begin
      for X of P loop
         if X = Int128'First then
            Overflowed (Ctx);
         else
            X := -X;
         end if;
      end loop;
   end Negate;

   function Prem (A, B : Poly; Ctx : in out Context) return Poly is
      N  : constant Integer := Degree_Of (A);
      M  : constant Integer := Degree_Of (B);
      R  : Poly := A;
      S  : Integer := 1;
      Lc : Int128 := 0;
      C  : Int128;
      T  : Int128;
   begin
      if N < 0 or else M < 0 then
         Bad (Ctx, Zero_Polynomial);
      elsif N < M then
         Primitive (R, Ctx);
      else
         Lc := B (M);
         for I in reverse M .. N loop
            C := R (I);
            if Ctx.Status = Ok and then C /= 0 then
               S := S * Sign (Lc);
               for J in 0 .. I loop
                  T :=
                    (if J >= I - M then Mul (C, B (J - (I - M)), Ctx) else 0);
                  R (J) := Sub (Mul (Lc, R (J), Ctx), T, Ctx);
               end loop;
               R (I) := 0;
               Primitive (R, Ctx);
            end if;
         end loop;
         if S < 0 then
            Negate (R, Ctx);
         end if;
      end if;
      return R;
   end Prem;

   procedure Primitive (P : in out Poly; Ctx : in out Context) is
      G : Int128 := 0;
   begin
      if Ctx.Status = Ok then
         for X of P loop
            if X = Int128'First then
               Overflowed (Ctx);
            else
               G := Gcd (G, abs X);
            end if;
         end loop;
         if Ctx.Status = Ok and then G > 1 then
            for X of P loop
               X := X / G;
            end loop;
         end if;
      end if;
   end Primitive;
end Ricemath_Roots.Sturm.Poly_Ops;
