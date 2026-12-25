with Ada.Numerics.Generic_Elementary_Functions;
pragma
  Annotate
    (GNATcheck,
     Exempt_On,
     "Metrics_LSLOC",
     "One dogleg algorithm shares one work record; subunits would copy it");
pragma
  Annotate
    (GNATcheck,
     Exempt_On,
     "Improper_Returns",
     "An early exit returns the failed outcome at once; a flag would be longer");

package body Ricemath_Roots.Generic_Systems
  with SPARK_Mode => Off
is
   --  The method is the dogleg method of src/system.rs: Householder QR with
   --  column pivoting, a trust region and Broyden updates.
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   use type Interfaces.Unsigned_64;
   Eps  : constant Real := Real'Model_Epsilon;
   Many : constant := Max_Unknowns;
   subtype Sq_Vector is Vector (1 .. Many * Many);
   type Perm_Array is array (1 .. Many) of Positive;
   type Eval_Kind is (Good, Refused, Not_Finite);

   type Workspace is record
      N                    : Natural := 0;
      X, Fv, Fnw, Xn       : Vector (1 .. Many) := [others => 0.0];
      P, Pn, G, T, Jp      : Vector (1 .. Many) := [others => 0.0];
      Beta, Rd, Sc         : Vector (1 .. Many) := [others => 0.0];
      Jac, Qr              : Sq_Vector := [others => 0.0];
      Perm                 : Perm_Array := [others => 1];
      Evals, Jevals, Iters : Interfaces.Unsigned_32 := 0;
      Fail                 : Status_Kind := Ok;
      Reason               : System_Reason := Bad_Count;
      Bad_X, Bad_Value     : Real := 0.0;
   end record;

   function Is_Finite (X : Real) return Boolean;
   function Rmax (A, B : Real) return Real;
   function Rmin (A, B : Real) return Real;
   function Infinity return Real;
   function Sqrt (X : Real) return Real;
   function Dot (A, B : Vector; N : Natural) return Real;
   function Max_Abs (A : Vector; N : Natural) return Real;
   function Scaled_Norm (W : Workspace) return Real;
   function Positive_Finite (V : Vector; N : Natural) return Boolean;
   function Check
     (X0 : Vector; O : System_Options; Reason : out System_Reason)
      return Boolean;
   procedure Pivot (W : in out Workspace; K : Positive; Best_Sq : out Real);
   procedure Reflect (W : in out Workspace; K : Positive);
   procedure Factor
     (W : in out Workspace; Singular : out Boolean; Cond : out Real);
   procedure Newton_Step (W : in out Workspace);
   procedure Segment (W : in out Workspace; D : Real);
   procedure Dogleg (W : in out Workspace; Newton : Boolean; D, Gg, Tt : Real);
   procedure Direction
     (W        : in out Workspace;
      Singular : out Boolean;
      Cond     : out Real;
      Gg       : out Real;
      Tt       : out Real);
   procedure Accept_Step (W : in out Workspace);
   function Update_Radius (D, Ratio, Pnorm : Real) return Real;
   procedure Set_Scales (W : in out Workspace; O : System_Options);
   --  Broyden update with the old J (and J p in W.T), then the new point.
   procedure Accept_Step (W : in out Workspace) is
      N  : constant Natural := W.N;
      Pp : constant Real := Dot (W.P, W.P, N);
      R  : Real;
   begin
      if Pp > 0.0 then
         for I in 1 .. N loop
            R := (W.Fnw (I) - W.Fv (I) - W.T (I)) / Pp;
            for J in 1 .. N loop
               W.Jac ((I - 1) * N + J) :=
                 W.Jac ((I - 1) * N + J) + R * W.P (J);
            end loop;
         end loop;
      end if;
      W.X (1 .. N) := W.Xn (1 .. N);
      W.Fv (1 .. N) := W.Fnw (1 .. N);
   end Accept_Step;
   function Check
     (X0 : Vector; O : System_Options; Reason : out System_Reason)
      return Boolean
   is
      N    : constant Natural := X0'Length;
      Good : Boolean := True;
   begin
      Reason := Bad_Count;
      if N = 0 or else N > Many then
         Good := False;
      else
         for V of X0 loop
            if not Is_Finite (V) then
               Good := False;
               Reason := Bad_Start;
            end if;
         end loop;
         if Good
           and then (not Is_Finite (O.F_Tol)
                     or else O.F_Tol < 0.0
                     or else not Is_Finite (O.X_Tol)
                     or else O.X_Tol < 0.0)
         then
            Good := False;
            Reason := Bad_Tolerance;
         elsif Good and then O.Max_Evals = 0 then
            Good := False;
            Reason := Bad_Max_Evals;
         elsif Good
           and then O.Has_Scale
           and then not Positive_Finite (O.Scale, N)
         then
            Good := False;
            Reason := Bad_Scale;
         elsif Good
           and then O.Has_Step
           and then not Positive_Finite (O.Step, N)
         then
            Good := False;
            Reason := Bad_Step;
         end if;
      end if;
      return Good;
   end Check;
   function Default_Options return System_Options
   is (F_Tol     => Rmax (1.0E-10, 32.0 * Eps),
       X_Tol     => 8.0 * Eps,
       Max_Evals => 10_000,
       Has_Scale => False,
       Has_Step  => False,
       Scale     => [others => 1.0],
       Step      => [others => 1.0]);
   --  Factors J, computes the Newton step, g = J^T F and Jp = J g.
   procedure Direction
     (W        : in out Workspace;
      Singular : out Boolean;
      Cond     : out Real;
      Gg       : out Real;
      Tt       : out Real)
   is
      N : constant Natural := W.N;
      S : Real;
   begin
      Factor (W, Singular, Cond);
      if not Singular then
         Newton_Step (W);
      end if;
      for J in 1 .. N loop
         S := 0.0;
         for I in 1 .. N loop
            S := S + W.Jac ((I - 1) * N + J) * W.Fv (I);
         end loop;
         W.G (J) := S;
      end loop;
      for I in 1 .. N loop
         S := 0.0;
         for J in 1 .. N loop
            S := S + W.Jac ((I - 1) * N + J) * W.G (J);
         end loop;
         W.Jp (I) := S;
      end loop;
      Gg := Dot (W.G, W.G, N);
      Tt := Dot (W.Jp, W.Jp, N);
   end Direction;
   --  Fills W.P with the dogleg step of trust radius D. Gg = |g|^2,
   --  Tt = |J g|^2.
   procedure Dogleg (W : in out Workspace; Newton : Boolean; D, Gg, Tt : Real)
   is
      N     : constant Natural := W.N;
      Gnorm : constant Real := Sqrt (Gg);
      Alpha : constant Real := Gg / Tt;
      Len   : constant Real := Alpha * Gnorm;
   begin
      if Newton and then Sqrt (Dot (W.Pn, W.Pn, N)) <= D then
         W.P (1 .. N) := W.Pn (1 .. N);
      elsif not Is_Finite (Len) or else Len >= D then
         for I in 1 .. N loop
            W.P (I) := -(D / Gnorm) * W.G (I);
         end loop;
      else
         for I in 1 .. N loop
            W.P (I) := -Alpha * W.G (I);
         end loop;
         if Newton then
            Segment (W, D);
         end if;
      end if;
   end Dogleg;
   function Dot (A, B : Vector; N : Natural) return Real is
      S : Real := 0.0;
   begin
      for I in 1 .. N loop
         S := S + A (I) * B (I);
      end loop;
      return S;
   end Dot;
   procedure Factor
     (W : in out Workspace; Singular : out Boolean; Cond : out Real)
   is
      N       : constant Natural := W.N;
      Best_Sq : Real;
      Norm    : Real;
      X0      : Real;
      Alpha   : Real;
   begin
      W.Qr (1 .. N * N) := W.Jac (1 .. N * N);
      for K in 1 .. N loop
         W.Perm (K) := K;
      end loop;
      for K in 1 .. N loop
         Pivot (W, K, Best_Sq);
         Norm := Sqrt (Best_Sq);
         if Norm /= Norm or else Norm <= 0.0 then
            W.Rd (K) := 0.0;
            W.Beta (K) := 0.0;
         else
            X0 := W.Qr ((K - 1) * N + K);
            Alpha := (if X0 > 0.0 then -Norm else Norm);
            W.Qr ((K - 1) * N + K) := X0 - Alpha;
            W.Rd (K) := Alpha;
            W.Beta (K) := 1.0 / (Norm * (Norm + abs X0));
            Reflect (W, K);
         end if;
      end loop;
      declare
         Big   : constant Real := abs W.Rd (1);
         Small : constant Real := abs W.Rd (N);
      begin
         Singular := Small /= Small or else Small <= Real (N) * Eps * Big;
         Cond := (if Singular then Infinity else Big / Small);
      end;
   end Factor;
   function Infinity return Real is
      Big : Real := Real'Last;
   begin
      Big := Big * 2.0;
      return Big;
   end Infinity;
   function Is_Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);
   function Max_Abs (A : Vector; N : Natural) return Real is
      M : Real := 0.0;
   begin
      for I in 1 .. N loop
         if abs A (I) > M then
            M := abs A (I);
         end if;
      end loop;
      return M;
   end Max_Abs;
   --  Solves J pn = -F with the factors of Factor.
   procedure Newton_Step (W : in out Workspace) is
      N : constant Natural := W.N;
      S : Real;
   begin
      for I in 1 .. N loop
         W.T (I) := -W.Fv (I);
      end loop;
      for K in 1 .. N loop
         S := 0.0;
         for I in K .. N loop
            S := S + W.Qr ((I - 1) * N + K) * W.T (I);
         end loop;
         S := S * W.Beta (K);
         for I in K .. N loop
            W.T (I) := W.T (I) - S * W.Qr ((I - 1) * N + K);
         end loop;
      end loop;
      for K in reverse 1 .. N loop
         S := W.T (K);
         for J in K + 1 .. N loop
            S := S - W.Qr ((K - 1) * N + J) * W.T (J);
         end loop;
         W.T (K) := S / W.Rd (K);
      end loop;
      for K in 1 .. N loop
         W.Pn (W.Perm (K)) := W.T (K);
      end loop;
   end Newton_Step;
   --  Householder QR with column pivoting of a copy of J.
   procedure Pivot (W : in out Workspace; K : Positive; Best_Sq : out Real) is
      N    : constant Natural := W.N;
      Best : Positive := K;
      S    : Real;
   begin
      Best_Sq := -1.0;
      for J in K .. N loop
         S := 0.0;
         for I in K .. N loop
            S := S + W.Qr ((I - 1) * N + J) * W.Qr ((I - 1) * N + J);
         end loop;
         if S > Best_Sq then
            Best_Sq := S;
            Best := J;
         end if;
      end loop;
      if Best /= K then
         for I in 1 .. N loop
            declare
               Tmp : constant Real := W.Qr ((I - 1) * N + K);
            begin
               W.Qr ((I - 1) * N + K) := W.Qr ((I - 1) * N + Best);
               W.Qr ((I - 1) * N + Best) := Tmp;
            end;
         end loop;
         declare
            Tmp : constant Positive := W.Perm (K);
         begin
            W.Perm (K) := W.Perm (Best);
            W.Perm (Best) := Tmp;
         end;
      end if;
   end Pivot;
   function Positive_Finite (V : Vector; N : Natural) return Boolean is
      Ok_All : Boolean := True;
   begin
      for I in 1 .. N loop
         if not Is_Finite (V (I)) or else V (I) <= 0.0 then
            Ok_All := False;
         end if;
      end loop;
      return Ok_All;
   end Positive_Finite;
   procedure Reflect (W : in out Workspace; K : Positive) is
      N : constant Natural := W.N;
      S : Real;
   begin
      for J in K + 1 .. N loop
         S := 0.0;
         for I in K .. N loop
            S := S + W.Qr ((I - 1) * N + K) * W.Qr ((I - 1) * N + J);
         end loop;
         S := S * W.Beta (K);
         for I in K .. N loop
            W.Qr ((I - 1) * N + J) :=
              W.Qr ((I - 1) * N + J) - S * W.Qr ((I - 1) * N + K);
         end loop;
      end loop;
   end Reflect;
   function Rmax (A, B : Real) return Real
   is (if A /= A or else B > A then B else A);
   function Rmin (A, B : Real) return Real
   is (if A /= A or else B < A then B else A);
   function Scaled_Norm (W : Workspace) return Real is
      S : Real := 0.0;
      Q : Real;
   begin
      for I in 1 .. W.N loop
         Q := W.X (I) / W.Sc (I);
         S := S + Q * Q;
      end loop;
      return Sqrt (S);
   end Scaled_Norm;
   --  The point on the segment from the Cauchy point to the Newton point
   --  with length D.
   procedure Segment (W : in out Workspace; D : Real) is
      N                  : constant Natural := W.N;
      A, B, C, Disc, Tau : Real;
   begin
      for I in 1 .. N loop
         W.T (I) := W.Pn (I) - W.P (I);
      end loop;
      A := Dot (W.T, W.T, N);
      B := Dot (W.P, W.T, N);
      C := Dot (W.P, W.P, N) - D * D;
      Disc := Sqrt (Rmax (B * B - A * C, 0.0));
      Tau := (if B > 0.0 then -C / (B + Disc) else (Disc - B) / A);
      Tau := Rmin (Rmax (Tau, 0.0), 1.0);
      for I in 1 .. N loop
         W.P (I) := W.P (I) + Tau * W.T (I);
      end loop;
   end Segment;
   --  The unknowns are scaled: the start sets the scales.
   procedure Set_Scales (W : in out Workspace; O : System_Options) is
   begin
      for J in 1 .. W.N loop
         if O.Has_Scale then
            W.Sc (J) := O.Scale (J);
         elsif W.X (J) = 0.0 then
            W.Sc (J) := 1.0;
         else
            W.Sc (J) := abs W.X (J);
         end if;
      end loop;
   end Set_Scales;
   function Sqrt (X : Real) return Real
   is (if X /= X then X else Math.Sqrt (X));
   function Update_Radius (D, Ratio, Pnorm : Real) return Real
   is (if Ratio < 0.25
       then Pnorm * 0.25
       elsif Ratio > 0.75 and then Pnorm >= 0.8 * D
       then 2.0 * D
       else D);

   generic
      with procedure F (X : Vector; Fx : out Vector; Allowed : out Boolean);
      with procedure Jac (X : Vector; Jx : out Vector; Allowed : out Boolean);
      Use_Jac : Boolean;
   function Solve (X0 : Vector; O : System_Options) return System_Outcome;

   function Solve (X0 : Vector; O : System_Options) return System_Outcome is
      --  State of the outer loop.
      type Loop_State is record
         Done      : Boolean := False;
         Stop      : System_Stop := Residual;
         Need_Jac  : Boolean := True;
         Rejects   : Natural := 0;
         Updates   : Natural := 0;
         Fnorm2, D : Real := 0.0;
         Cond      : Real := 0.0;
         Singular  : Boolean := False;
         Gg, Tt    : Real := 0.0;
      end record;

      --  Calls F at Pt. A value that is not finite is Not_Finite.
      procedure Eval
        (W    : in out Workspace;
         Pt   : Vector;
         Res  : out Vector;
         Kind : out Eval_Kind);
      procedure Column
        (W    : in out Workspace;
         O    : System_Options;
         J    : Positive;
         Done : out Boolean);
      procedure Refresh
        (W : in out Workspace; O : System_Options; Proceed : out Boolean);
      procedure Trial (W : in out Workspace; Fnorm2 : Real; Ratio : out Real);
      function Small_Stop
        (W : Workspace; O : System_Options) return System_Stop;
      procedure Steps
        (W : in out Workspace; O : System_Options; S : in out Loop_State);
      procedure Round
        (W : in out Workspace; O : System_Options; S : in out Loop_State);
      --  One difference column; Done is false when both steps are refused.
      procedure Column
        (W    : in out Workspace;
         O    : System_Options;
         J    : Positive;
         Done : out Boolean)
      is
         N    : constant Natural := W.N;
         Xj   : constant Real := W.X (J);
         H0   : constant Real :=
           (if O.Has_Step
            then O.Step (J)
            else Sqrt (Eps) * Rmax (abs Xj, W.Sc (J)));
         H    : Real;
         Pt   : Vector (1 .. N);
         Res  : Vector (1 .. N);
         Kind : Eval_Kind;
         Try  : Natural := 0;
      begin
         Done := False;
         while not Done and then Try < 2 and then W.Fail = Ok loop
            Try := Try + 1;
            H := (if Try = 1 then H0 else -H0);
            Pt := W.X (1 .. N);
            Pt (J) := Xj + H;
            H := Pt (J) - Xj;
            Eval (W, Pt, Res, Kind);
            if Kind = Good then
               for I in 1 .. N loop
                  W.Jac ((I - 1) * N + J) :=
                    (Res (I) - W.Fv (I)) / H * W.Sc (J);
               end loop;
               Done := True;
            elsif Kind = Not_Finite then
               W.Fail := Non_Finite_Value;
            end if;
         end loop;
      end Column;
      procedure Eval
        (W    : in out Workspace;
         Pt   : Vector;
         Res  : out Vector;
         Kind : out Eval_Kind)
      is
         Allowed : Boolean;
      begin
         W.Evals := W.Evals + 1;
         F (Pt, Res, Allowed);
         Kind := Good;
         if not Allowed then
            Kind := Refused;
         else
            for I in Res'Range loop
               if Kind = Good and then not Is_Finite (Res (I)) then
                  Kind := Not_Finite;
                  W.Bad_X := Pt (Pt'First + I - Res'First);
                  W.Bad_Value := Res (I);
               end if;
            end loop;
         end if;
      end Eval;
      --  Computes J at x. Ok is false when the call limit or an error stops
      --  the run (an error sets W.Fail).
      procedure Refresh
        (W : in out Workspace; O : System_Options; Proceed : out Boolean)
      is
         N    : constant Natural := W.N;
         Done : Boolean;
      begin
         Proceed := True;
         if Use_Jac then
            declare
               Pt      : constant Vector := W.X (1 .. N);
               Jx      : Vector (1 .. N * N);
               Allowed : Boolean;
            begin
               W.Jevals := W.Jevals + 1;
               Jac (Pt, Jx, Allowed);
               if not Allowed then
                  W.Fail := Invalid_Input;
                  W.Reason := Jacobian_Refused;
               elsif not (for all V of Jx => Is_Finite (V)) then
                  W.Fail := Invalid_Input;
                  W.Reason := Jacobian_Not_Finite;
               else
                  for K in 1 .. N * N loop
                     W.Jac (K) := Jx (K) * W.Sc ((K - 1) mod N + 1);
                  end loop;
               end if;
               Proceed := W.Fail = Ok;
            end;
         elsif Interfaces.Unsigned_64 (W.Evals) + Interfaces.Unsigned_64 (N)
           > Interfaces.Unsigned_64 (O.Max_Evals)
         then
            Proceed := False;
         else
            for J in 1 .. N loop
               if Proceed then
                  Column (W, O, J, Done);
                  if not Done then
                     if W.Fail = Ok then
                        W.Fail := Invalid_Input;
                        W.Reason := Step_Refused;
                     end if;
                     Proceed := False;
                  end if;
               end if;
            end loop;
         end if;
      end Refresh;
      --  One round of the outer loop.
      procedure Round
        (W : in out Workspace; O : System_Options; S : in out Loop_State)
      is
         Jac_Ok : Boolean := True;
      begin
         if Max_Abs (W.Fv, W.N) <= O.F_Tol then
            S.Stop := Residual;
            S.Done := True;
            return;
         end if;
         if S.Need_Jac then
            Refresh (W, O, Jac_Ok);
            if not Jac_Ok then
               S.Stop := Evaluation_Limit;
               S.Done := True;
            else
               S.Updates := 0;
               S.Rejects := 0;
            end if;
         end if;
         if not S.Done then
            Direction (W, S.Singular, S.Cond, S.Gg, S.Tt);
            if S.Gg /= S.Gg or else S.Gg <= 0.0 then
               S.Stop := No_Progress;
               S.Done := True;
            else
               Steps (W, O, S);
            end if;
         end if;
      end Round;
      function Small_Stop
        (W : Workspace; O : System_Options) return System_Stop
      is (if Max_Abs (W.Fv, W.N) <= Sqrt (Rmax (O.F_Tol, Eps))
          then Step
          else No_Progress);
      --  The steps of one Jacobian, until it is time for a new one or the
      --  run ends.
      procedure Steps
        (W : in out Workspace; O : System_Options; S : in out Loop_State)
      is
         N                        : constant Natural := W.N;
         Leave                    : Boolean := False;
         Pnorm, Ratio, Tiny, Fmax : Real;
      begin
         while not Leave and then not S.Done loop
            Dogleg (W, not S.Singular, S.D, S.Gg, S.Tt);
            Pnorm := Sqrt (Dot (W.P, W.P, N));
            if W.Evals >= O.Max_Evals then
               S.Stop := Evaluation_Limit;
               S.Done := True;
            else
               Trial (W, S.Fnorm2, Ratio);
               S.D := Update_Radius (S.D, Ratio, Pnorm);
               Tiny := O.X_Tol * Rmax (Scaled_Norm (W), 1.0);
               if Ratio > 1.0E-4 then
                  Accept_Step (W);
                  S.Fnorm2 := Dot (W.Fv, W.Fv, N);
                  S.Updates := S.Updates + 1;
                  S.Rejects := 0;
                  Fmax := Max_Abs (W.Fv, N);
                  if Fmax <= O.F_Tol then
                     S.Stop := Residual;
                     S.Done := True;
                  elsif Pnorm <= O.X_Tol * Rmax (Scaled_Norm (W), 1.0) then
                     S.Stop := Small_Stop (W, O);
                     S.Done := True;
                  else
                     S.Need_Jac := S.Updates >= N;
                     Leave := True;
                  end if;
               else
                  S.Rejects := S.Rejects + 1;
                  if S.D <= Tiny then
                     S.Stop := Small_Stop (W, O);
                     S.Done := True;
                  elsif S.Rejects >= 2 and then S.Updates > 0 then
                     S.Need_Jac := True;
                     Leave := True;
                  end if;
               end if;
            end if;
         end loop;
      end Steps;
      --  Calls F at x + scale * p; leaves J p in W.T and gives the ratio
      --  of the actual to the predicted reduction of |F|^2 (negative when
      --  the step is refused).
      procedure Trial (W : in out Workspace; Fnorm2 : Real; Ratio : out Real)
      is
         N                        : constant Natural := W.N;
         Pt                       : Vector (1 .. N);
         Res                      : Vector (1 .. N);
         Kind                     : Eval_Kind;
         S                        : Real;
         Pred, Actual, Pred_Norm2 : Real;
      begin
         for J in 1 .. N loop
            W.Xn (J) := W.X (J) + W.Sc (J) * W.P (J);
         end loop;
         Pt := W.Xn (1 .. N);
         W.Iters := W.Iters + 1;
         Eval (W, Pt, Res, Kind);
         W.Fnw (1 .. N) := Res;
         for I in 1 .. N loop
            S := 0.0;
            for J in 1 .. N loop
               S := S + W.Jac ((I - 1) * N + J) * W.P (J);
            end loop;
            W.T (I) := S;
         end loop;
         Ratio := -1.0;
         if Kind = Good then
            Pred_Norm2 := 0.0;
            for I in 1 .. N loop
               S := W.Fv (I) + W.T (I);
               Pred_Norm2 := Pred_Norm2 + S * S;
            end loop;
            Pred := Fnorm2 - Pred_Norm2;
            Actual := Fnorm2 - Dot (W.Fnw, W.Fnw, N);
            if Pred > 0.0 then
               Ratio := Actual / Pred;
            elsif Actual > 0.0 then
               Ratio := 1.0;
            end if;
         end if;
      end Trial;

      W      : Workspace;
      S      : Loop_State;
      Reason : System_Reason;
      Kind   : Eval_Kind;
      Res    : Vector (1 .. X0'Length);
      Result : System_Outcome;
   begin
      if not Check (X0, O, Reason) then
         Result := (Status => Invalid_Input, Reason => Reason);
         return Result;
      end if;
      W.N := X0'Length;
      W.X (1 .. W.N) := X0;
      Set_Scales (W, O);
      Eval (W, X0, Res, Kind);
      W.Fv (1 .. W.N) := Res;
      if Kind = Refused then
         return (Status => Invalid_Input, Reason => Start_Refused);
      elsif Kind = Not_Finite then
         return
           (Status => Non_Finite_Value, X => W.Bad_X, Value => W.Bad_Value);
      end if;
      S.Fnorm2 := Dot (W.Fv, W.Fv, W.N);
      S.D := 100.0 * Rmax (Scaled_Norm (W), 1.0);
      S.Cond := Infinity;
      while not S.Done loop
         Round (W, O, S);
      end loop;
      if W.Fail = Invalid_Input then
         return (Status => Invalid_Input, Reason => W.Reason);
      elsif W.Fail = Non_Finite_Value then
         return
           (Status => Non_Finite_Value, X => W.Bad_X, Value => W.Bad_Value);
      end if;
      declare
         Root : System_Root :=
           (Stop                 => S.Stop,
            Residual             => Max_Abs (W.Fv, W.N),
            Condition            => S.Cond,
            Iterations           => W.Iters,
            Evaluations          => W.Evals,
            Jacobian_Evaluations => W.Jevals,
            N                    => W.N,
            X                    => [others => 0.0],
            F                    => [others => 0.0]);
      begin
         Root.X (1 .. W.N) := W.X (1 .. W.N);
         Root.F (1 .. W.N) := W.Fv (1 .. W.N);
         return (Status => Ok, Root => Root);
      end;
   end Solve;

   function Solve_System
     (X0 : Vector; O : System_Options := Default_Options) return System_Outcome
   is
      procedure No_Jac (X : Vector; Jx : out Vector; Allowed : out Boolean);
      procedure No_Jac (X : Vector; Jx : out Vector; Allowed : out Boolean) is
      begin
         Jx := [others => 0.0];
         Allowed := X'Length > 0;
      end No_Jac;
      function Run is new Solve (F, No_Jac, False);
   begin
      return Run (X0, O);
   end Solve_System;

   function Solve_System_With_Jacobian
     (X0 : Vector; O : System_Options := Default_Options) return System_Outcome
   is
      function Run is new Solve (F, Jac, True);
   begin
      return Run (X0, O);
   end Solve_System_With_Jacobian;
end Ricemath_Roots.Generic_Systems;
pragma Annotate (GNATcheck, Exempt_Off, "Improper_Returns");
pragma Annotate (GNATcheck, Exempt_Off, "Metrics_LSLOC");
