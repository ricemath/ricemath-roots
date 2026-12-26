with Ricemath_Roots.Long_Float_Roots;

package body Ricemath_Roots.Sturm
  with SPARK_Mode => Off
is
   --  Exact arithmetic with explicit overflow checks; no exception is used.
   Len  : constant := Max_Degree + 1;
   Zero : constant Poly := [others => 0];
   type Context is record
      Status : Result_Status := Ok;
      Reason : Reason_Kind := None;
   end record;
   type Square_Free is record
      Part       : Poly;
      Degree     : Natural;
      Gcd_Degree : Natural;
   end record;
   type Pt_Kind is (Neg_Inf, Pos_Inf, Rational);
   type Pt is record
      Kind     : Pt_Kind;
      Num, Den : Int128;
   end record;
   type Float_Poly is array (Index) of Long_Float;
   procedure Bad (Ctx : in out Context; R : Reason_Kind);
   procedure Overflowed (Ctx : in out Context);
   function Mul (A, B : Int128; Ctx : in out Context) return Int128;
   function Add (A, B : Int128; Ctx : in out Context) return Int128;
   function Sub (A, B : Int128; Ctx : in out Context) return Int128;
   function Sign (X : Int128) return Integer;
   function Degree_Of (P : Poly) return Integer;
   function Gcd (A, B : Int128) return Int128;
   function To_Float (X : Int128) return Long_Float;
   procedure Primitive (P : in out Poly; Ctx : in out Context);
   procedure Negate (P : in out Poly; Ctx : in out Context);
   function Derivative
     (P : Poly; D : Natural; Ctx : in out Context) return Poly;
   function Prem (A, B : Poly; Ctx : in out Context) return Poly;
   function Exact_Div (A, B : Poly; Ctx : in out Context) return Poly;
   function Square_Free_Of (P : Poly; Ctx : in out Context) return Square_Free;
   function Load_Ints (V : Int128_Array; Ctx : in out Context) return Poly;
   function Load (C : Coefficients; Ctx : in out Context) return Poly;
   procedure Build
     (C : Poly; Seq : out Sequence; Size : out Positive; Ctx : in out Context);
   function Sign_At (P : Poly; X : Pt; Ctx : in out Context) return Integer;
   function Variations
     (Seq : Sequence; Size : Positive; X : Pt; Ctx : in out Context)
      return Natural;
   function Count_Between
     (Seq : Sequence; Size : Positive; A, B : Pt; Ctx : in out Context)
      return Natural;
   function Rat (N, D : Long_Long_Integer; Ctx : in out Context) return Pt;
   procedure Clear_Denominators
     (Num, Den : Coefficients;
      P        : out Poly;
      Size     : out Natural;
      Ctx      : in out Context);
   function Count_In
     (C                          : Poly;
      A_Num, A_Den, B_Num, B_Den : Long_Long_Integer;
      Ctx                        : in out Context) return Natural;
   function Count_All (C : Poly; Ctx : in out Context) return Natural;
   procedure Finish (Ctx : Context; Count : Natural; Result : out Outcome);
   function Make_Pt (P : Int128; S : Natural; Ctx : in out Context) return Pt;
   function Dyadic (P : Int128; S : Natural) return Long_Float;
   function Horner
     (C : Float_Poly; D : Natural; X : Long_Float) return Long_Float;
   type Frame is record
      Lo, Hi : Int128;
      S, K   : Natural;
   end record;
   type Frame_Stack is array (1 .. 128) of Frame;

   procedure Iso_Step
     (Seq       : Sequence;
      Size      : Positive;
      F         : Frame;
      Stack     : in out Frame_Stack;
      Top       : in out Natural;
      Intervals : in out Interval_Array;
      N         : in out Natural;
      Ctx       : in out Context);
   function Refine_One
     (F   : Float_Poly;
      D   : Natural;
      Iv  : Interval;
      Tol : Long_Float;
      Ctx : in out Context) return Refined_Root;

   function Add (A, B : Int128; Ctx : in out Context) return Int128 is
      R : Int128 := 0;
   begin
      if (B > 0 and then A > Int128'Last - B)
        or else (B < 0 and then A < Int128'First - B)
      then
         Overflowed (Ctx);
      else
         R := A + B;
      end if;
      return R;
   end Add;

   procedure Bad (Ctx : in out Context; R : Reason_Kind) is
   begin
      if Ctx.Status = Ok then
         Ctx := (Invalid_Input, R);
      end if;
   end Bad;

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

   function Degree_Of (P : Poly) return Integer is
      D : Integer := -1;
   begin
      for I in reverse Index loop
         if D < 0 and then P (I) /= 0 then
            D := I;
         end if;
      end loop;
      return D;
   end Degree_Of;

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

   function Dyadic (P : Int128; S : Natural) return Long_Float
   is (To_Float (P) / 2.0**S);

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

   procedure Finish (Ctx : Context; Count : Natural; Result : out Outcome) is
   begin
      Result :=
        (Status => Ctx.Status,
         Reason => Ctx.Reason,
         Count  => (if Ctx.Status = Ok then Count else 0),
         others => <>);
   end Finish;

   function Gcd (A, B : Int128) return Int128 is
      X : Int128 := A;
      Y : Int128 := B;
      T : Int128;
   begin
      while Y /= 0 loop
         T := X rem Y;
         X := Y;
         Y := T;
      end loop;
      return X;
   end Gcd;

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

   procedure Isolate_Real_Roots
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
   end Isolate_Real_Roots;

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

   function Mul (A, B : Int128; Ctx : in out Context) return Int128 is
      R : Int128 := 0;
   begin
      if A /= 0 and then B /= 0 then
         if A = Int128'First
           or else B = Int128'First
           or else abs A > Int128'Last / abs B
         then
            Overflowed (Ctx);
         else
            R := A * B;
         end if;
      end if;
      return R;
   end Mul;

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

   procedure Overflowed (Ctx : in out Context) is
   begin
      if Ctx.Status = Ok then
         Ctx := (Overflow, None);
      end if;
   end Overflowed;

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

   procedure Refine_Real_Roots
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
   end Refine_Real_Roots;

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

   function Sign (X : Int128) return Integer
   is (if X < 0 then -1 elsif X > 0 then 1 else 0);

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

   function Sub (A, B : Int128; Ctx : in out Context) return Int128 is
      R : Int128 := 0;
   begin
      if (B < 0 and then A > Int128'Last + B)
        or else (B > 0 and then A < Int128'First + B)
      then
         Overflowed (Ctx);
      else
         R := A - B;
      end if;
      return R;
   end Sub;

   function To_Float (X : Int128) return Long_Float is
      M      : constant Int128 :=
        (if X = Int128'First then Int128'Last else abs X);
      Acc    : Long_Float := 0.0;
      Shifts : constant array (1 .. 4) of Int128 := [2**96, 2**64, 2**32, 1];
   begin
      for Shift of Shifts loop
         Acc :=
           Acc * 4_294_967_296.0 + Long_Float ((M / Shift) mod 4_294_967_296);
      end loop;
      return (if X < 0 then -Acc else Acc);
   end To_Float;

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
end Ricemath_Roots.Sturm;
