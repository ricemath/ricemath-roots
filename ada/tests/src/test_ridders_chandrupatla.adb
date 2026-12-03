with Ada.Unchecked_Conversion;
with AUnit.Assertions; use AUnit.Assertions;
with Generic_Replay;
with Interfaces;       use Interfaces;
with Ricemath_Roots.Generic_Roots;

package body Test_Ridders_Chandrupatla
  with SPARK_Mode => Off
is
   --  Tests exercise free floating inputs and stateful callbacks.
   use Ricemath_Roots;
   type Unsigned_32_Array is array (Positive range <>) of Unsigned_32;
   generic
      type Real is digits <>;
      Path : String;
      Want : Positive;
      Bisect_Total : Long_Long_Integer;
   procedure Check (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package R is new Generic_Roots (Real);
      package G is new Generic_Replay (Real, R, Path);
      function From_Bits is new
        Ada.Unchecked_Conversion (Unsigned_32, IEEE_Float_32);
      Bad        : Real := 0.0;
      Mode       : Natural := 0;
      Calls      : Unsigned_32 := 0;
      function F (X : Real) return Real;
      function F (X : Real) return Real is
      begin
         Calls := Calls + 1;
         return
           (case Mode is
              when 1      => X * X + 1.0,
              when 2      => Bad,
              when 3      => 1.0 / (X - 0.5),
              when 4      => X - 1.0,
              when 5      => X - 2.0,
              when 6      =>
                (if X = 0.0 or else X = 1.0 or else X = 2.0
                 then X * X - 2.0
                 else Bad),
              when others => X * X - 2.0);
      end F;
      function Rid is new R.Ridders (F);
      function Cha is new R.Chandrupatla (F);
      Is_Ridders : Boolean := True;
      function Solve
        (A, B : Real; O : R.Options := R.Default_Options) return R.Root_Outcome
      is (if Is_Ridders then Rid (A, B, O) else Cha (A, B, O));
      procedure Solver
        (C      : G.Case_Data;
         P      : in out G.Probe;
         O      : R.Options;
         Result : out R.Root_Outcome;
         Run    : out Boolean);
      procedure Solver
        (C      : G.Case_Data;
         P      : in out G.Probe;
         O      : R.Options;
         Result : out R.Root_Outcome;
         Run    : out Boolean)
      is
         function Probe_F (X : Real) return Real
         is (G.F (P, X));
         function Rid is new R.Ridders (Probe_F);
         function Cha is new R.Chandrupatla (Probe_F);
      begin
         Result :=
           (if Is_Ridders then Rid (C.A, C.B, O) else Cha (C.A, C.B, O));
         Run := True;
      end Solver;
      function Bound (C : G.Case_Data) return G.Counter
      is ((if Is_Ridders then 2 else 3) * G.Bisection_Bound (C));
      procedure Replay is new G.Replay (Solver, Bound);
      procedure Verify_Errors;
      procedure Verify_Zeros;
      procedure Verify_Errors is
         O : R.Options := R.Default_Options;
         V : R.Root_Outcome;
      begin
         Mode := 1;
         V := Solve (-1.0, 1.0);
         Assert
           (V.Status = No_Sign_Change
            and then V.Error.Lo = -1.0
            and then V.Error.Hi = 1.0
            and then V.Error.F_Lo = 2.0
            and then V.Error.F_Hi = 2.0,
            "no sign change fields");
         for Bits of Unsigned_32_Array'(16#7FC0_0000#, 16#7F80_0000#) loop
            Bad := Real (From_Bits (Bits));
            Mode := 2;
            V := Solve (-1.0, 1.0);
            Assert
              (V.Status = Non_Finite_Value
               and then V.Error.X = -1.0
               and then (if Bad /= Bad
                         then V.Error.Value /= V.Error.Value
                         else V.Error.Value = Bad),
               "nonfinite end fields");
         end loop;
         Mode := 3;
         V := Solve (-1.0, 2.0);
         Assert
           (V.Status = Non_Finite_Value
            and then V.Error.X = 0.5
            and then V.Error.Value > Real'Last,
            "nonfinite midpoint fields");
         Calls := 0;
         V := Solve (Real (From_Bits (16#7FC0_0000#)), 1.0);
         Assert
           (V.Status = Invalid_Input
            and then V.Error.Reason = Bad_Bracket
            and then Calls = 0,
            "invalid bracket");
         O.Xtol := -1.0;
         V := Solve (-1.0, 1.0, O);
         Assert
           (V.Status = Invalid_Input
            and then V.Error.Reason = Bad_Xtol
            and then Calls = 0,
            "invalid tolerance");
         O := R.Default_Options;
         O.Max_Iter := 0;
         V := Solve (-1.0, 1.0, O);
         Assert
           (V.Status = Invalid_Input
            and then V.Error.Reason = Bad_Max_Iter
            and then Calls = 0,
            "invalid budget");
         O.Max_Iter := 1;
         Mode := 0;
         V := Solve (0.0, 2.0, O);
         Assert
           (V.Status = Iteration_Limit
            and then V.Error.Iterations = 1
            and then V.Error.Evaluations = Calls
            and then Calls = (if Is_Ridders then 4 else 3)
            and then V.Error.Last_Lo <= V.Error.Best
            and then V.Error.Best <= V.Error.Last_Hi
            and then (V.Error.Last_Lo**2 - 2.0) * (V.Error.Last_Hi**2 - 2.0)
                     < 0.0,
            "limit fields");
         if not Is_Ridders then
            Assert
              (V.Error.Best = 1.0
               and then V.Error.Last_Lo = 1.0
               and then V.Error.Last_Hi = 2.0,
               "Chandrupatla limit");
         else
            Mode := 6;
            Bad := Real (From_Bits (16#7FC0_0000#));
            V := Solve (0.0, 2.0);
            Assert
              (V.Status = Non_Finite_Value
               and then V.Error.X > 1.4
               and then V.Error.X < 1.5
               and then V.Error.Value /= V.Error.Value,
               "nonfinite correction");
         end if;
      end Verify_Errors;
      procedure Verify_Zeros is
         V : R.Root_Outcome;
      begin
         Mode := 4;
         V := Solve (5.0, 1.0);
         Assert
           (V.Status = Ok
            and then V.Root.Root = 1.0
            and then V.Root.Value = 0.0
            and then V.Root.Stop = Exact_Zero
            and then V.Root.Evaluations = 1,
            "endpoint zero reversed");
         V := Solve (-2.0, 1.0);
         Assert
           (V.Status = Ok
            and then V.Root.Root = 1.0
            and then V.Root.Stop = Exact_Zero
            and then V.Root.Evaluations = 2,
            "second endpoint zero");
         Mode := 5;
         V := Solve (4.0, 0.0);
         Assert
           (V.Status = Ok
            and then V.Root.Root = 2.0
            and then V.Root.Value = 0.0
            and then V.Root.Stop = Exact_Zero
            and then V.Root.Evaluations = 3,
            "midpoint zero");
         Mode := 0;
         V := Solve (2.0, 0.0);
         Assert
           (V.Status = Ok
            and then abs (V.Root.Root - 1.4142135623730951)
                     <= 4.0 * Real'Model_Epsilon,
            "reversed square root");
         V := Solve (1.0, 2.0, (0.0, 0.0, 2000));
         Assert
           (V.Status = Ok
            and then V.Root.Stop = No_Progress
            and then V.Root.Hi = Real'Succ (V.Root.Lo),
            "neighboring floats");
      end Verify_Zeros;
      Report     : G.Report;
   begin
      for Kind in Boolean loop
         Is_Ridders := Kind;
         Replay (Report);
         Assert
           (Report.Rows = Want and then Report.Skipped = 0, "replay rows");
         Assert
           (Report.Evaluations < Bisect_Total,
            "total_evaluations_beat_bisection");
         Verify_Errors;
         Verify_Zeros;
      end loop;
   end Check;
   procedure Check_Long is new
     Check (Long_Float, "../tests/fixtures/problems.tsv", 204, 9492);
   procedure Check_Float is new
     Check (Float, "../tests/fixtures/problems_f32.tsv", 193, 6156);
   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ridders and Chandrupatla");
   end Name;
   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Check_Long'Access, "Long_Float routes and edge cases");
      Register_Routine (T, Check_Float'Access, "Float routes and edge cases");
   end Register_Tests;
end Test_Ridders_Chandrupatla;
