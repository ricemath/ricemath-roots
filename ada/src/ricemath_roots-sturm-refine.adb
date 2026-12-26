with Ricemath_Roots.Sturm.Types;
with Ricemath_Roots.Sturm.Arith;
with Ricemath_Roots.Sturm.Poly_Load;
with Ricemath_Roots.Long_Float_Roots;

package body Ricemath_Roots.Sturm.Refine
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   use Ricemath_Roots.Sturm.Arith;
   use Ricemath_Roots.Sturm.Poly_Load;
   function Horner
     (C : Float_Poly; D : Natural; X : Long_Float) return Long_Float
   is
      Acc : Long_Float := 0.0;
   begin
      for I in reverse 0 .. D loop
         Acc := Acc * X + C (I);
      end loop;
      return Acc;
   end Horner;

   procedure Refine
     (C         : Coefficients;
      Intervals : Interval_Array;
      Tolerance : Long_Float;
      Roots     : out Refined_Array;
      Result    : out Outcome)
   is
      Ctx : Context;
      P   : constant Poly := Load (C, Ctx);
      Sf  : Square_Free;
      F   : Float_Poly := [others => 0.0];
   begin
      Roots := [others => (0.0, 0.0)];
      if Ctx.Status = Ok and then Roots'Length < Intervals'Length then
         Bad (Ctx, Output_Too_Short);
      end if;
      if Ctx.Status = Ok
        and then (Tolerance /= Tolerance or else Tolerance < 0.0)
      then
         Bad (Ctx, Bad_Tolerance);
      end if;
      if Ctx.Status = Ok then
         Sf := Square_Free_Of (P, Ctx);
         for I in 0 .. Sf.Degree loop
            F (I) := To_Float (Sf.Part (I));
         end loop;
      end if;
      for I in 0 .. Intervals'Length - 1 loop
         if Ctx.Status = Ok then
            Roots (Roots'First + I) :=
              Refine_One
                (F,
                 Sf.Degree,
                 Intervals (Intervals'First + I),
                 Tolerance,
                 Ctx);
         end if;
      end loop;
      Finish (Ctx, Intervals'Length, Result);
   end Refine;

   function Refine_One
     (F   : Float_Poly;
      D   : Natural;
      Iv  : Interval;
      Tol : Long_Float;
      Ctx : in out Context) return Refined_Root
   is
      Lo    : Long_Float := Iv.Lo;
      Hi    : Long_Float := Iv.Hi;
      Fhi   : Long_Float;
      Fm    : Long_Float;
      M     : Long_Float;
      R     : Refined_Root := (Iv.Hi, 0.0);
      Found : Boolean := False;
      Moved : Boolean := False;

      function Eval (X : Long_Float) return Long_Float
      is (Horner (F, D, X));

      function Brent_F is new Long_Float_Roots.Brent (F => Eval);
   begin
      if Lo /= Lo or else Hi /= Hi or else Lo > Hi then
         Bad (Ctx, Bad_Interval);
      else
         Fhi := Eval (Hi);
         Found := Hi - Lo = 0.0 or else Fhi = 0.0;
         if not Found and then Eval (Lo) = 0.0 then
            --  The root at Lo belongs to the neighbour: move Lo inward.
            for Unused in 1 .. 200 loop
               if not Found and then not Moved then
                  M := Lo / 2.0 + Hi / 2.0;
                  Fm := Eval (M);
                  if Fm = 0.0 then
                     Found := True;
                     R := (M, 0.0);
                  elsif (Fm < 0.0) /= (Fhi < 0.0) then
                     Lo := M;
                     Moved := True;
                  else
                     Hi := M;
                     Fhi := Fm;
                  end if;
               end if;
            end loop;
         end if;
         if not Found then
            declare
               O     : constant Long_Float_Roots.Options :=
                 (Xtol => Tol, Rtol => 2.0 * 2.0**(-52), Max_Iter => 200);
               Out_R : constant Long_Float_Roots.Root_Outcome :=
                 Brent_F (Lo, Hi, O);
            begin
               case Out_R.Status is
                  when Ok              =>
                     R := (Out_R.Root.Root, Out_R.Root.Hi - Out_R.Root.Lo);

                  when Iteration_Limit =>
                     R :=
                       (Out_R.Error.Best,
                        Out_R.Error.Last_Hi - Out_R.Error.Last_Lo);

                  when No_Sign_Change  =>
                     Bad (Ctx, No_Sign_Change);

                  when others          =>
                     Bad (Ctx, Refinement_Failed);
               end case;
            end;
         end if;
      end if;
      return R;
   end Refine_One;
end Ricemath_Roots.Sturm.Refine;
