with Ricemath_Roots.Sturm.Arith;

package body Ricemath_Roots.Sturm.Poly_More
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Arith;
   procedure Clear_Denominators
     (Num, Den : Coefficients;
      P        : out Poly;
      Size     : out Natural;
      Ctx      : in out Context)
   is
      L : Int128 := 1;
      G : Int128;
      D : Int128;
   begin
      P := Zero;
      Size := Num'Length;
      if Num'Length /= Den'Length then
         Bad (Ctx, Lengths_Differ);
      elsif Num'Length > Len then
         Bad (Ctx, Degree_Above_30);
      else
         for I in Den'Range loop
            if Den (I) = 0 then
               Bad (Ctx, Zero_Denominator);
            elsif Ctx.Status = Ok then
               D := abs Int128 (Den (I));
               G := Gcd (L, D);
               L := Mul (L / G, D, Ctx);
            end if;
         end loop;
         for I in 0 .. Num'Length - 1 loop
            if Ctx.Status = Ok then
               P (I) :=
                 Mul
                   (Int128 (Num (Num'First + I)),
                    L / Int128 (Den (Den'First + I)),
                    Ctx);
            end if;
         end loop;
      end if;
   end Clear_Denominators;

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
end Ricemath_Roots.Sturm.Poly_More;
