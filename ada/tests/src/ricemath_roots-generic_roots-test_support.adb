with Ada.Unchecked_Conversion;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Roots.Generic_Roots.Float_Ops;
package body Ricemath_Roots.Generic_Roots.Test_Support
  with SPARK_Mode => Off is
   --  Test-only child can inspect private helpers without exporting them.
   function As_Float is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_32, Float);
   procedure Check is
      package Ops is new Ricemath_Roots.Generic_Roots.Float_Ops;
      use Ops;
      Calls : Natural := 0;
      Mode : Natural := 0;
      Nan : constant Real := Real (As_Float (16#7FC0_0000#));
      function F (X : Real) return Real;
      function Solve is new Bisect (F);
      procedure Begin_Run is new Start (F);
      O : Options := Default_Options;
      R, Reverse_Root : Root_Outcome;
      procedure Check_Helpers;
      procedure Check_Helpers is
         Tiny : constant Real := Real'Scaling
           (1.0, Real'Machine_Emin - Real'Machine_Mantissa);
         Inf : constant Real := Next_Up (Real'Last);
      begin
         Assert (Next_Up (1.0) = 1.0 + Epsilon and then
                 Next_Down (1.0) = 1.0 - Epsilon / 2.0, "one step");
         Assert (Next_Up (0.0) = Tiny and then Next_Up (-0.0) = Tiny
                 and then Next_Down (0.0) = -Tiny and then
                 Next_Down (-0.0) = -Tiny and then Tiny > 0.0,
                 "smallest subnormals");
         Assert (Inf > Real'Last and then Next_Up (Inf) = Inf and then
                 Next_Up (-Inf) = -Real'Last and then
                 Next_Down (-Real'Last) = -Inf, "infinity steps");
         Assert (Is_NaN (Next_Up (Nan)) and then
                 Is_NaN (Next_Down (Nan)), "NaN identity");
         Assert (Midpoint (-Max_Value, Max_Value) = 0.0 and then
                 Midpoint (Max_Value, Max_Value) = Max_Value and then
                 Midpoint (1.0, 2.0) = 1.5, "finite midpoint");
         Assert (Opposite_Signs (-1.0, 2.0) and then
                 not Opposite_Signs (0.0, 2.0) and then
                 not Opposite_Signs (-0.0, -2.0) and then
                 not Opposite_Signs (Nan, 2.0), "strict signs");
         Assert (Fmin (Nan, 2.0) = 2.0 and then Fmax (2.0, Nan) = 2.0,
                 "NaN extrema");
         Assert (Min_Positive > Tiny and then not Is_Finite (Inf)
                 and then not Is_Finite (Nan), "float constants");
         Assert (Copy_Sign (3.0, -0.0) = -3.0 and then
                 Ceiling (1.5) = 2.0 and then Floor (-1.5) = -2.0
                 and then Sqrt (4.0) = 2.0, "math helpers");
      end Check_Helpers;
      procedure Check_Start;
      procedure Check_Start is
         S : Bracket_Info;
         Done : Boolean;
      begin
         Mode := 1;
         Calls := 0;
         Begin_Run (3.0, 0.0, Default_Options, S, Done, R);
         Assert (not Done and then S.Lo = 0.0 and then S.Hi = 3.0
                 and then S.F_Lo = -1.0 and then S.F_Hi = 2.0
                 and then S.Evaluations = 2 and then Calls = 2,
                 "start orders and checks");
         R := Solve (1.0, 3.0);
         Assert (R.Status = Ok and then R.Root.Root = 1.0 and then
                 R.Root.Lo = 1.0 and then R.Root.Hi = 1.0 and then
                 R.Root.Stop = Exact_Zero and then R.Root.Evaluations = 1
                 and then R.Root.Iterations = 0, "lower endpoint");
         R := Solve (1.0, -3.0);
         Assert (R.Status = Ok and then R.Root.Evaluations = 2 and then
                 R.Root.Lo = 1.0 and then R.Root.Hi = 1.0, "upper endpoint");
         O := (0.0, 0.0, 1);
         R := Solve (3.0, 0.0, O);
         Assert (R.Status = Iteration_Limit and then
                 R.Error.Last_Lo = 0.0 and then R.Error.Last_Hi = 1.5
                 and then R.Error.Best = 1.5 and then
                 R.Error.Evaluations = 3, "ordered bracket and best");
         Mode := 2;
         R := Solve (-1.0, 1.0);
         Assert (R.Status = No_Sign_Change and then R.Error.F_Lo = 2.0
                 and then R.Error.F_Hi = 2.0, "same signs");
         Mode := 3;
         R := Solve (-1.0, 1.0);
         Assert (R.Status = Non_Finite_Value and then R.Error.X = -1.0,
                 "nonfinite lower value");
         Mode := 4;
         R := Solve (0.0, 2.0);
         Assert (R.Status = Non_Finite_Value and then R.Error.X = 2.0,
                 "nonfinite upper value");
         Mode := 5;
         R := Solve (0.0, 2.0);
         Assert (R.Status = Non_Finite_Value and then R.Error.X = 1.0,
                 "nonfinite midpoint value");
         Calls := 0;
         R := Solve (Nan, 2.0);
         Assert (R.Status = Invalid_Input and then
                 R.Error.Reason = Bad_Bracket and then Calls = 0,
                 "invalid bracket before evaluation");
         R := Solve (-Next_Up (Real'Last), 2.0);
         Assert (R.Status = Invalid_Input and then Calls = 0,
                 "infinite endpoint before evaluation");
         O.Xtol := -1.0;
         R := Solve (Nan, 2.0, O);
         Assert (R.Status = Invalid_Input and then
                 R.Error.Reason = Bad_Xtol and then Calls = 0,
                 "options checked first");
      end Check_Start;
      function F (X : Real) return Real is
      begin
         Calls := Calls + 1;
         return (case Mode is
           when 0 => X * X - 2.0,
           when 1 => X - 1.0,
           when 2 => X * X + 1.0,
           when 3 => Nan,
           when 4 => (if X = 2.0 then Nan else -1.0),
           when 5 => (if X = 1.0 then Nan else X - 1.0),
           when others => X * X * X - 2.0 * X - 5.0);
      end F;
   begin
      Check_Helpers;
      R := Solve (0.0, 2.0);
      Reverse_Root := Solve (2.0, 0.0);
      Assert (R.Status = Ok and then R.Root.Stop = Tolerance and then
              R.Root.Root = Reverse_Root.Root.Root and then
              abs (R.Root.Root - Sqrt (2.0)) <=
                Real'Max (Tolerance (O, R.Root.Root), 4.0 * Epsilon),
              "sqrt and reversed bracket");
      Assert (R.Root.Evaluations = R.Root.Iterations + 2 and then
              R.Root.Value = R.Root.Root * R.Root.Root - 2.0 and then
              Converged (O, R.Root.Lo, R.Root.Hi, R.Root.Root),
              "root properties");
      O := (0.0, 0.0, 2000);
      R := Solve (0.0, 2.0, O);
      Assert (R.Status = Ok and then R.Root.Stop = No_Progress and then
              Next_Up (R.Root.Lo) = R.Root.Hi, "neighbouring floats");
      Check_Start;
      Mode := 1;
      O := (0.0, 0.0, 1);
      R := Solve (-Real'Last, Real'Last, O);
      Assert (R.Status = Iteration_Limit and then R.Error.Iterations = 1
              and then R.Error.Last_Lo <= R.Error.Best and then
              R.Error.Best <= R.Error.Last_Hi, "huge bracket limit");
   end Check;
end Ricemath_Roots.Generic_Roots.Test_Support;
