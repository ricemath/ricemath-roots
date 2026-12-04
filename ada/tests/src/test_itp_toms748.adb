with Ada.Unchecked_Conversion;
with AUnit.Assertions; use AUnit.Assertions;
with Generic_Replay;
with Interfaces;       use Interfaces;
with Ricemath_Roots.Generic_Roots;

package body Test_ITP_TOMS748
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
      use type R.Error_Info;
      function From_Bits is new
        Ada.Unchecked_Conversion (Unsigned_32, IEEE_Float_32);
      Is_ITP : Boolean := True;
      Bad    : Real := 0.0;
      Scale  : Real := 1.0;
      Mode   : Natural := 0;
      Calls  : Unsigned_32 := 0;
      function F (X : Real) return Real;
      function F (X : Real) return Real is
      begin
         Calls := Calls + 1;
         return
           (case Mode is
              when 1      => X * X + 1.0,
              when 2      => Bad,
              when 3      => 1.0 / X,
              when 4      => X - 1.0,
              when 5      => X - 4.0,
              when 6      => (if X * X < 2.0 then -1.0 else 1.0),
              when 7      => Scale * (X * X - 2.0),
              when 8      => (if X < 0.3 then -1.0 else 1.0),
              when 9      => (X - 2.0)**2 - 4.0,
              when 10     => X**3 + X - 6.0,
              when others => X * X - 2.0);
      end F;
      function Itp is new R.ITP (F);
      function Tom is new R.TOMS748 (F);
      function Solve
        (A, B : Real; O : R.Options := R.Default_Options) return R.Root_Outcome
      is (if Is_ITP then Itp (A, B, O) else Tom (A, B, O));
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
         function Itp is new R.ITP (Probe_F);
         function Tom is new R.TOMS748 (Probe_F);
      begin
         Result := (if Is_ITP then Itp (C.A, C.B, O) else Tom (C.A, C.B, O));
         Run := True;
      end Solver;
      function Bound (C : G.Case_Data) return G.Counter
      is (if Is_ITP
          then G.Bisection_Bound (C) + 1
          else 3 * G.Bisection_Bound (C));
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
            and then V.Error = (No_Sign_Change, -1.0, 1.0, 2.0, 2.0),
            "sign");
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
         V := Solve (-1.0, 1.0);
         Assert
           (V.Status = Non_Finite_Value
            and then V.Error.X = 0.0
            and then V.Error.Value > Real'Last,
            "nonfinite midpoint fields");
         Calls := 0;
         V := Solve (Real (From_Bits (16#7FC0_0000#)), 1.0);
         Assert
           (V.Status = Invalid_Input
            and then Calls = 0
            and then V.Error = (Invalid_Input, Bad_Bracket),
            "bracket");
         O.Xtol := -1.0;
         V := Solve (-1.0, 1.0, O);
         Assert
           (V.Status = Invalid_Input
            and then Calls = 0
            and then V.Error = (Invalid_Input, Bad_Xtol),
            "invalid tolerance");
         O := R.Default_Options;
         O.Max_Iter := 0;
         V := Solve (-1.0, 1.0, O);
         Assert
           (V.Status = Invalid_Input
            and then Calls = 0
            and then V.Error = (Invalid_Input, Bad_Max_Iter),
            "budget");
         O.Max_Iter := 1;
         Mode := 0;
         V := Solve (0.0, 2.0, O);
         Assert
           (V.Status = Iteration_Limit
            and then V.Error.Iterations = 1
            and then V.Error.Evaluations = Calls
            and then Calls = 3
            and then V.Error.Last_Lo <= V.Error.Best
            and then V.Error.Best <= V.Error.Last_Hi
            and then (V.Error.Last_Lo**2 - 2.0) * (V.Error.Last_Hi**2 - 2.0)
                     < 0.0,
            "limit fields");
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
         Mode := 5;
         V := Solve (10.0, 2.0);
         Assert
           (V.Status = Ok
            and then V.Root.Root = 4.0
            and then V.Root.Value = 0.0
            and then V.Root.Stop = Exact_Zero
            and then V.Root.Evaluations = 3,
            "midpoint zero");
         Mode := 4;
         V := Solve (0.0, 1.0);
         Assert (V.Status = Ok and then V.Root.Evaluations = 2, "right zero");
         V := Solve (0.0, 2.0);
         Assert
           (V.Status = Ok and then V.Root.Evaluations = 3, "interior zero");
         Mode := 0;
         V := Solve (2.0, 0.0);
         Assert
           (V.Status = Ok
            and then abs (V.Root.Root - 1.4142135623730951)
                     <= 4.0 * Real'Model_Epsilon,
            "reversed square root");
         Mode := 6;
         V := Solve (1.0, 2.0, (0.0, 0.0, 2000));
         Assert
           (V.Status = Ok
            and then V.Root.Stop = No_Progress
            and then V.Root.Hi = Real'Succ (V.Root.Lo),
            "neighboring floats");
      end Verify_Zeros;
      procedure Verify_Interpolation;
      procedure Verify_Interpolation is
         V : R.Root_Outcome;
      begin
         Mode := 4;
         V := Solve (0.0, 2.0);
         Assert
           (V.Status = Ok
            and then V.Root.Root = 1.0
            and then V.Root.Value = 0.0
            and then V.Root.Iterations = 1
            and then V.Root.Evaluations = 3,
            "exact secant");
         Mode := 0;
         V := Solve (1.0, 2.0, (1.0, 0.0, 1));
         Assert
           (V.Status = Ok
            and then V.Root.Root = 1.0
            and then V.Root.Stop = Tolerance
            and then V.Root.Iterations = 0
            and then V.Root.Evaluations = 2,
            "width equality before step");
         Mode := 7;
         for Power in -1 .. 1 loop
            Scale := Real'Scaling (1.0, Power * (Real'Max_Exponent - 4));
            V := Solve (0.0, 2.0);
            Assert
              (V.Status = Ok
               and then abs (V.Root.Root - 1.4142135623730951)
                        <= R.Tolerance (R.Default_Options, V.Root.Root),
               "scaled fit");
         end loop;
         Mode := 8;
         V := Solve (0.0, 1.0);
         Assert
           (V.Status = Ok and then V.Root.Lo <= 0.3 and then V.Root.Hi >= 0.3,
            "repeated ordinates fallback");
         Mode := 9;
         V := Solve (2.0, 6.0);
         Assert
           (V.Status = Ok and then abs (V.Root.Root - 4.0) <= 1.0e-5,
            "quadratic fit");

         Mode := 10;
         V := Solve (0.0, 2.0);
         Assert
           (V.Status = Ok and then abs (F (V.Root.Root)) < 1.0e-4,
            "cubic fit");
      end Verify_Interpolation;
      Report : G.Report;
   begin
      for Kind in Boolean loop
         Is_ITP := Kind;
         Replay (Report);
         Assert (Report.Rows = Want and then Report.Skipped = 0, "rows");
         Assert
           (Report.Evaluations < Bisect_Total,
            "total_evaluations_beat_bisection");
         Verify_Errors;
         Verify_Zeros;
         Verify_Interpolation;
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
      return AUnit.Format ("ITP and TOMS748");
   end Name;
   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Check_Long'Access, "Long_Float routes and edge cases");
      Register_Routine (T, Check_Float'Access, "Float routes and edge cases");
   end Register_Tests;
end Test_ITP_TOMS748;
