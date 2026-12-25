with Ada.Numerics.Generic_Elementary_Functions;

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
   function Infinity return Real is separate;
   function Sqrt (X : Real) return Real;
   function Dot (A, B : Vector; N : Natural) return Real is separate;
   function Max_Abs (A : Vector; N : Natural) return Real is separate;
   function Scaled_Norm (W : Workspace) return Real is separate;
   function Positive_Finite (V : Vector; N : Natural) return Boolean is separate;
   function Check
     (X0 : Vector; O : System_Options; Reason : out System_Reason)
      return Boolean is separate;
   procedure Pivot (W : in out Workspace; K : Positive; Best_Sq : out Real) is separate;
   procedure Reflect (W : in out Workspace; K : Positive) is separate;
   procedure Factor
     (W : in out Workspace; Singular : out Boolean; Cond : out Real) is separate;
   procedure Newton_Step (W : in out Workspace) is separate;
   procedure Segment (W : in out Workspace; D : Real) is separate;
   procedure Dogleg (W : in out Workspace; Newton : Boolean; D, Gg, Tt : Real) is separate;
   procedure Direction
     (W        : in out Workspace;
      Singular : out Boolean;
      Cond     : out Real;
      Gg       : out Real;
      Tt       : out Real) is separate;
   procedure Accept_Step (W : in out Workspace) is separate;
   function Update_Radius (D, Ratio, Pnorm : Real) return Real;
   procedure Set_Scales (W : in out Workspace; O : System_Options) is separate;
   function Default_Options return System_Options
   is (F_Tol     => Rmax (1.0E-10, 32.0 * Eps),
       X_Tol     => 8.0 * Eps,
       Max_Evals => 10_000,
       Has_Scale => False,
       Has_Step  => False,
       Scale     => [others => 1.0],
       Step      => [others => 1.0]);
   function Is_Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);
   function Rmax (A, B : Real) return Real
   is (if A /= A or else B > A then B else A);
   function Rmin (A, B : Real) return Real
   is (if A /= A or else B < A then B else A);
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
         Kind : out Eval_Kind) is separate;
      procedure Column
        (W    : in out Workspace;
         O    : System_Options;
         J    : Positive;
         Done : out Boolean) is separate;
      procedure Refresh
        (W : in out Workspace; O : System_Options; Proceed : out Boolean) is separate;
      procedure Trial (W : in out Workspace; Fnorm2 : Real; Ratio : out Real) is separate;
      function Small_Stop
        (W : Workspace; O : System_Options) return System_Stop;
      procedure Steps
        (W : in out Workspace; O : System_Options; S : in out Loop_State) is separate;
      procedure Round
        (W : in out Workspace; O : System_Options; S : in out Loop_State) is separate;
      function Small_Stop
        (W : Workspace; O : System_Options) return System_Stop
      is (if Max_Abs (W.Fv, W.N) <= Sqrt (Rmax (O.F_Tol, Eps))
          then Step
          else No_Progress);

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
