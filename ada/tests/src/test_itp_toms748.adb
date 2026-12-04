with Ada.Unchecked_Conversion;
with AUnit.Assertions; use AUnit.Assertions;
with Generic_Replay;
with Interfaces; use Interfaces;
with Ricemath_Roots.Generic_Roots;
package body Test_ITP_TOMS748 with SPARK_Mode => Off is
   --  Stateful callbacks and nonfinite inputs require free floating arithmetic.
   use Ricemath_Roots;
   generic
      type Real is digits <>;
      Path : String; Want : Positive; Total : Long_Long_Integer;
   procedure Check (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package R is new Generic_Roots (Real);
      package G is new Generic_Replay (Real, R, Path);
      function From_Bits is new
        Ada.Unchecked_Conversion (Unsigned_32, IEEE_Float_32);
      Is_ITP : Boolean := True;
      Mode : Natural := 0; Calls : Unsigned_32 := 0;
      Bad : Real := 0.0; Scale : Real := 1.0;
      V : R.Root_Outcome; Report : G.Report;
      function F (X : Real) return Real;
      function F (X : Real) return Real is
      begin
         Calls := Calls + 1;
         return (case Mode is
            when 1 => X * X + 1.0, when 2 => Bad, when 3 => 1.0 / X,
            when 4 => X - 1.0, when 5 => X - 4.0,
            when 6 => (if X * X < 2.0 then -1.0 else 1.0),
            when 7 => Scale * (X * X - 2.0),
            when 8 => (if X < 0.3 then -1.0 else 1.0),
            when 9 => (X - 2.0)**2 - 4.0, when 10 => X**3 + X - 6.0,
            when others => X * X - 2.0);
      end F;
      function Itp is new R.ITP (F); function Tom is new R.TOMS748 (F);
      procedure Run (M : Natural; A, B : Real;
         O : R.Options := R.Default_Options);
      procedure Run (M : Natural; A, B : Real;
         O : R.Options := R.Default_Options) is
      begin
         Mode := M; Calls := 0;
         V := (if Is_ITP then Itp (A, B, O) else Tom (A, B, O));
      end Run;
      procedure Solver (C : G.Case_Data; P : in out G.Probe; O : R.Options;
         Result : out R.Root_Outcome; Run : out Boolean);
      procedure Solver (C : G.Case_Data; P : in out G.Probe; O : R.Options;
         Result : out R.Root_Outcome; Run : out Boolean) is
         function Probe_F (X : Real) return Real is (G.F (P, X));
         function Itp is new R.ITP (Probe_F);
         function Tom is new R.TOMS748 (Probe_F);
      begin
         Result := (if Is_ITP then Itp (C.A, C.B, O) else Tom (C.A, C.B, O));
         Run := True;
      end Solver;
      function Bound (C : G.Case_Data) return G.Counter
      is (if Is_ITP then G.Bisection_Bound (C) + 1
          else 3 * G.Bisection_Bound (C));
      procedure Replay is new G.Replay (Solver, Bound);
   begin
      for Kind in Boolean loop
         Is_ITP := Kind; Replay (Report);
         Assert (Report.Rows = Want and then Report.Skipped = 0
            and then Report.Evaluations < Total, "replay and bounds");
         Run (1, -1.0, 1.0);
         Assert (V.Status = No_Sign_Change, "no sign change");
         for Infinity in Boolean loop
            Bad := Real (From_Bits
              ((if Infinity then 16#7F80_0000# else 16#7FC0_0000#)));
            Run (2, -1.0, 1.0);
            Assert (V.Status = Non_Finite_Value and then V.Error.X = -1.0,
               "nonfinite endpoint");
            Run (0, Bad, 1.0);
            Assert (V.Status = Invalid_Input and then Calls = 0, "bad end");
         end loop;
         Run (3, -1.0, 1.0);
         Assert (V.Status = Non_Finite_Value and then V.Error.X = 0.0,
            "nonfinite interior");
         Run (0, 0.0, 2.0, (-1.0, 0.0, 100));
         Assert (V.Status = Invalid_Input and then Calls = 0, "bad xtol");
         Run (0, 0.0, 2.0, (0.0, 0.0, 1));
         Assert (V.Status = Iteration_Limit and then V.Error.Iterations = 1
            and then V.Error.Evaluations = Calls and then Calls = 3
            and then V.Error.Last_Lo <= V.Error.Best
            and then V.Error.Best <= V.Error.Last_Hi
            and then V.Error.Last_Lo**2 <= 2.0
            and then V.Error.Last_Hi**2 >= 2.0, "limit fields");
         for N in 1 .. 3 loop
            Run (4, (if N = 1 then 5.0 else 0.0),
                 (if N = 3 then 2.0 else 1.0));
            Assert (V.Status = Ok and then V.Root.Root = 1.0
               and then V.Root.Value = 0.0 and then V.Root.Stop = Exact_Zero
               and then V.Root.Evaluations = Unsigned_32 (N)
               and then V.Root.Iterations = (if N < 3 then 0 else 1), "zero");
         end loop;
         Run (5, (if Is_ITP then 6.0 else 10.0), 2.0);
         Assert (V.Status = Ok and then V.Root.Root = 4.0
            and then V.Root.Stop = Exact_Zero and then V.Root.Evaluations = 3,
            "exact secant");
         Run (0, 1.0, 2.0, (1.0, 0.0, 1));
         Assert (V.Status = Ok and then V.Root.Stop = Tolerance
            and then V.Root.Iterations = 0 and then V.Root.Evaluations = 2,
            "width equality before step");
         Run (0, 2.0, 0.0);
         Assert (V.Status = Ok and then abs (V.Root.Root - 1.4142135623730951)
            <= 4.0 * Real'Model_Epsilon, "reversed square root");
         Run ((if Is_ITP then 6 else 0), 1.0, 2.0, (0.0, 0.0, 2000));
         Assert (V.Status = Ok and then V.Root.Stop = No_Progress
            and then V.Root.Hi = Real'Succ (V.Root.Lo), "adjacent floats");
         for Power in -1 .. 1 loop
            Scale := Real'Scaling (1.0, Power * (Real'Machine_Emax - 4));
            Run (7, 0.0, 2.0);
            Assert (V.Status = Ok
               and then abs (V.Root.Root - 1.4142135623730951)
               <= R.Tolerance (R.Default_Options, V.Root.Root), "scaled fit");
         end loop;
         Run (8, 0.0, 1.0);
         Assert (V.Status = Ok and then V.Root.Lo <= 0.3
            and then V.Root.Hi >= 0.3, "repeated ordinates fallback");
         Run (9, 2.0, 6.0);
         Assert (V.Status = Ok and then abs (V.Root.Root - 4.0) <= 1.0e-5,
            "quadratic fit");
         Run (10, 0.0, 2.0);
         Assert (V.Status = Ok and then abs (F (V.Root.Root)) < 1.0e-4,
            "cubic fit");
      end loop;
   end Check;
   procedure Check_Long is new
     Check (Long_Float, "../tests/fixtures/problems.tsv", 204, 9492);
   procedure Check_Float is new
     Check (Float, "../tests/fixtures/problems_f32.tsv", 193, 6156);
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ITP and TOMS748");
   end Name;
   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Long'Access, "Long_Float routes and edges");
      Register_Routine (T, Check_Float'Access, "Float routes and edges");
   end Register_Tests;
end Test_ITP_TOMS748;
