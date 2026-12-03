with AUnit.Assertions; use AUnit.Assertions;
with Interfaces;
with Ada.Unchecked_Conversion;
with Ricemath_Roots.Generic_Roots;
with Ricemath_Roots.Generic_Roots.Float_Ops;
with Ricemath_Roots.Float_Roots;
with Ricemath_Roots.Long_Float_Roots;
package body Test_Bisect with SPARK_Mode => Off is
   --  Tests exercise free floating inputs and stateful callbacks.
   use Ricemath_Roots;
   use type Interfaces.Unsigned_32;
   function As_Float is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_32, Float);
   generic
      type Real is digits <>;
      with package Roots is new Generic_Roots (Real);
   procedure Check;
   procedure Check is
      use Roots;
      package Ops is new Roots.Float_Ops;
      use Ops;
      Calls : Natural := 0;
      Mode : Natural := 0;
      Nan : constant Real := Real (As_Float (16#7FC0_0000#));
      function F (X : Real) return Real;
      function Solve is new Bisect (F);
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
      begin
         Mode := 1;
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
   procedure Check_Float is new Check (Float, Float_Roots);
   procedure Check_Long is new Check (Long_Float, Long_Float_Roots);
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Cubic (X : Long_Float) return Long_Float is
        (X * X * X - 2.0 * X - 5.0);
      function Solve is new Long_Float_Roots.Bisect (Cubic);
      R : constant Long_Float_Roots.Root_Outcome := Solve (2.0, 3.0);
   begin
      Check_Float;
      Check_Long;
      Assert (R.Status = Ok and then R.Root.Stop = Tolerance and then
              abs (R.Root.Root - 2.0945514815423265) < 1.0e-11,
              "cubic tolerance");
   end Check_All;
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Bisect and float helpers");
   end Name;
   overriding procedure Register_Tests (T : in out Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Check_All'Access, "bracketing and float regressions");
   end Register_Tests;
end Test_Bisect;
