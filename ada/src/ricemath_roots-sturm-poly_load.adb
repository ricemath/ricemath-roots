with Ricemath_Roots.Sturm.Types;
with Ricemath_Roots.Sturm.Arith;
with Ricemath_Roots.Sturm.Poly_Ops;

package body Ricemath_Roots.Sturm.Poly_Load
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   use Ricemath_Roots.Sturm.Arith;
   use Ricemath_Roots.Sturm.Poly_Ops;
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

   function Load (C : Coefficients; Ctx : in out Context) return Poly is
      V : Int128_Array (0 .. Natural'Min (C'Length, Len) - 1);
      P : Poly := Zero;
   begin
      for I in V'Range loop
         V (I) := Int128 (C (C'First + I));
      end loop;
      if C'Length > Len then
         Bad (Ctx, Degree_Above_30);
      else
         P := Load_Ints (V, Ctx);
      end if;
      return P;
   end Load;

   function Load_Ints (V : Int128_Array; Ctx : in out Context) return Poly is
      P : Poly := Zero;
   begin
      if V'Length = 0 then
         Bad (Ctx, Empty_Polynomial);
      elsif V'Length > Len then
         Bad (Ctx, Degree_Above_30);
      else
         for I in V'Range loop
            P (I - V'First) := V (I);
         end loop;
         if Degree_Of (P) < 0 then
            Bad (Ctx, Zero_Polynomial);
         end if;
      end if;
      return P;
   end Load_Ints;

   function Square_Free_Of (P : Poly; Ctx : in out Context) return Square_Free
   is
      D      : constant Integer := Degree_Of (P);
      A      : Poly := P;
      B      : Poly := Zero;
      X      : Poly;
      Y      : Poly;
      Rm     : Poly;
      Dg     : Integer := 0;
      Result : Square_Free := (Zero, 0, 0);
      Done   : Boolean := False;
   begin
      if D < 0 then
         Bad (Ctx, Zero_Polynomial);
      else
         Primitive (A, Ctx);
         Result := (A, D, 0);
         if D > 0 then
            B := Derivative (A, D, Ctx);
            Primitive (B, Ctx);
            X := A;
            Y := B;
            while not Done and then Ctx.Status = Ok loop
               Rm := Prem (X, Y, Ctx);
               Done := Degree_Of (Rm) < 0;
               if not Done then
                  X := Y;
                  Y := Rm;
               end if;
            end loop;
            Dg := Degree_Of (Y);
            if Ctx.Status = Ok and then Dg > 0 then
               if Y (Dg) < 0 then
                  Negate (Y, Ctx);
               end if;
               X := Exact_Div (A, Y, Ctx);
               Primitive (X, Ctx);
               Result := (X, D - Dg, Dg);
            end if;
         end if;
      end if;
      return Result;
   end Square_Free_Of;
end Ricemath_Roots.Sturm.Poly_Load;
