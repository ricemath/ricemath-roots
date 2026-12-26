with Ricemath_Roots.Sturm.Types;
with Ricemath_Roots.Sturm.Arith;
with Ricemath_Roots.Sturm.Poly_Load;
with Ricemath_Roots.Sturm.Seq;
with Ricemath_Roots.Sturm.Misc;

package body Ricemath_Roots.Sturm.Iso
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   use Ricemath_Roots.Sturm.Arith;
   use Ricemath_Roots.Sturm.Poly_Load;
   use Ricemath_Roots.Sturm.Seq;
   use Ricemath_Roots.Sturm.Misc;
   procedure Iso_Step
     (Seq       : Sequence;
      Size      : Positive;
      F         : Frame;
      Stack     : in out Frame_Stack;
      Top       : in out Natural;
      Intervals : in out Interval_Array;
      N         : in out Natural;
      Ctx       : in out Context)
   is
      Lo2   : Int128;
      Hi2   : Int128;
      Mid   : Int128;
      Left  : Natural;
      At_Hi : Boolean;
      H     : Long_Float;
   begin
      if F.K = 1 then
         At_Hi := Sign_At (Seq (0), Make_Pt (F.Hi, F.S, Ctx), Ctx) = 0;
         H := Dyadic (F.Hi, F.S);
         if Ctx.Status = Ok and then N < Intervals'Length then
            Intervals (Intervals'First + N) :=
              (if At_Hi then (H, H) else (Dyadic (F.Lo, F.S), H));
            N := N + 1;
         end if;
      elsif F.K > 1 then
         Lo2 := Mul (F.Lo, 2, Ctx);
         Hi2 := Mul (F.Hi, 2, Ctx);
         Mid := Add (F.Lo, F.Hi, Ctx);
         Left :=
           Count_Between
             (Seq,
              Size,
              Make_Pt (Lo2, F.S + 1, Ctx),
              Make_Pt (Mid, F.S + 1, Ctx),
              Ctx);
         if Ctx.Status = Ok then
            Stack (Top + 1) :=
              (Mid, Hi2, F.S + 1, (if F.K > Left then F.K - Left else 0));
            Stack (Top + 2) := (Lo2, Mid, F.S + 1, Left);
            Top := Top + 2;
         end if;
      end if;
   end Iso_Step;

   procedure Isolate
     (C : Coefficients; Intervals : out Interval_Array; Result : out Outcome)
   is
      Ctx   : Context;
      P     : constant Poly := Load (C, Ctx);
      Bound : Outcome;
      Seq   : Sequence;
      Size  : Positive := 1;
      B     : Int128 := 1;
      Total : Natural := 0;
      N     : Natural := 0;
      Stack : Frame_Stack;
      Top   : Natural := 0;
      Cur   : Frame;
   begin
      Intervals := [others => (0.0, 0.0)];
      Stack := [others => (0, 0, 0, 0)];
      if Ctx.Status = Ok then
         Root_Bound (C, Bound);
         if Bound.Value >= 1.0e30 then
            Overflowed (Ctx);
         else
            Build (P, Seq, Size, Ctx);
            while Ctx.Status = Ok and then To_Float (B) <= Bound.Value loop
               B := Mul (B, 2, Ctx);
            end loop;
            Total :=
              Count_Between (Seq, Size, (Neg_Inf, 0, 1), (Pos_Inf, 0, 1), Ctx);
         end if;
      end if;
      if Ctx.Status = Ok and then Intervals'Length < Total then
         Bad (Ctx, Output_Too_Short);
      end if;
      if Ctx.Status = Ok then
         Top := 1;
         Stack (1) := (-B, B, 0, Total);
         while Top > 0 and then Ctx.Status = Ok loop
            Top := Top - 1;
            Cur := Stack (Top + 1);
            Iso_Step (Seq, Size, Cur, Stack, Top, Intervals, N, Ctx);
         end loop;
      end if;
      Finish (Ctx, N, Result);
   end Isolate;
end Ricemath_Roots.Sturm.Iso;
