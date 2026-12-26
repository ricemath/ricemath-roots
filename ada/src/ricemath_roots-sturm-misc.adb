with Ricemath_Roots.Sturm.Types;
with Ricemath_Roots.Sturm.Arith;
with Ricemath_Roots.Sturm.Poly_Load;
with Ricemath_Roots.Sturm.Seq;

package body Ricemath_Roots.Sturm.Misc
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   use Ricemath_Roots.Sturm.Arith;
   use Ricemath_Roots.Sturm.Poly_Load;
   use Ricemath_Roots.Sturm.Seq;
   procedure Has_Multiple_Root (C : Coefficients; Result : out Outcome) is
      Ctx : Context;
      P   : constant Poly := Load (C, Ctx);
      Sf  : Square_Free;
   begin
      if Ctx.Status = Ok then
         Sf := Square_Free_Of (P, Ctx);
      end if;
      Finish (Ctx, 0, Result);
      Result.Flag := Ctx.Status = Ok and then Sf.Gcd_Degree >= 1;
   end Has_Multiple_Root;

   procedure Real_Roots
     (C : Coefficients; Roots : out Refined_Array; Result : out Outcome)
   is
      Iv : Interval_Array (1 .. Max_Degree);
      R1 : Outcome;
   begin
      Roots := [others => (0.0, 0.0)];
      Isolate_Real_Roots (C, Iv, R1);
      if R1.Status /= Ok then
         Result := R1;
      elsif Roots'Length < R1.Count then
         Result := (Invalid_Input, Output_Too_Short, others => <>);
      else
         Refine_Real_Roots (C, Iv (1 .. R1.Count), 0.0, Roots, Result);
      end if;
   end Real_Roots;

   procedure Root_Bound (C : Coefficients; Result : out Outcome) is
      Ctx  : Context;
      P    : constant Poly := Load (C, Ctx);
      D    : constant Natural := Natural'Max (Degree_Of (P), 0);
      Lead : Long_Float := 1.0;
      M    : Long_Float := 0.0;
   begin
      if Ctx.Status = Ok then
         Lead :=
           To_Float (if P (D) = Int128'First then Int128'Last else abs P (D));
         for I in 0 .. D - 1 loop
            M :=
              Long_Float'Max
                (M,
                 To_Float
                   (if P (I) = Int128'First then Int128'Last else abs P (I))
                 / Lead);
         end loop;
      end if;
      Finish (Ctx, 0, Result);
      Result.Value := 1.0 + M;
   end Root_Bound;

   function Sign_Changes (C : Coefficients) return Natural is
      Last : Integer := 0;
      N    : Natural := 0;
      S    : Integer;
   begin
      for X of C loop
         S := (if X > 0 then 1 elsif X < 0 then -1 else 0);
         if S /= 0 then
            if Last /= 0 and then S /= Last then
               N := N + 1;
            end if;
            Last := S;
         end if;
      end loop;
      return N;
   end Sign_Changes;

   procedure Square_Free_Part
     (C : Coefficients; Output : out Int128_Array; Result : out Outcome)
   is
      Ctx : Context;
      P   : constant Poly := Load (C, Ctx);
      Sf  : Square_Free;
   begin
      Output := [others => 0];
      if Ctx.Status = Ok and then Output'Length < C'Length then
         Bad (Ctx, Output_Too_Short);
      end if;
      if Ctx.Status = Ok then
         Sf := Square_Free_Of (P, Ctx);
         for I in 0 .. C'Length - 1 loop
            Output (Output'First + I) := Sf.Part (I);
         end loop;
      end if;
      Finish (Ctx, (if Ctx.Status = Ok then Sf.Degree else 0), Result);
   end Square_Free_Part;

   procedure Sturm_Sequence
     (C : Coefficients; Seq : out Sequence; Result : out Outcome)
   is
      Ctx  : Context;
      P    : constant Poly := Load (C, Ctx);
      Size : Positive := 1;
   begin
      Seq := [others => Zero];
      if Ctx.Status = Ok then
         Build (P, Seq, Size, Ctx);
      end if;
      Finish (Ctx, Size, Result);
   end Sturm_Sequence;
end Ricemath_Roots.Sturm.Misc;
