with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions; use AUnit.Assertions;
with Generic_Replay;
with Interfaces;
with Ricemath_Roots.Float_Roots;
with Ricemath_Roots.Generic_Roots;
with Ricemath_Roots.Libm_Log2;
with Ricemath_Roots.Long_Float_Roots;
package body Test_Brent with SPARK_Mode => Off is
   --  Tests exercise non-finite values, bits and stateful callbacks.
   use Ricemath_Roots;
   use Interfaces;
   package LR renames Ricemath_Roots.Long_Float_Roots;
   function Bits is new Ada.Unchecked_Conversion (IEEE_Float_64, Unsigned_64);
   function Value is new Ada.Unchecked_Conversion (Unsigned_64, IEEE_Float_64);
   function Bits is new Ada.Unchecked_Conversion (IEEE_Float_32, Unsigned_32);
   function Value is new Ada.Unchecked_Conversion (Unsigned_32, IEEE_Float_32);
   function Wide (X : Unsigned_64) return Long_Float
   is (Long_Float (Value (X)));
   type Table_64 is array (Positive range <>) of Unsigned_64;
   type Table_32 is array (Positive range <>) of Unsigned_32;
   --  Pairs of input and result bits, made from libm 0.2.16 (the table of
   --  go/libm_test.go).
   Bits_64 : constant Table_64 :=
     (16#0000000000000001#, 16#C090C80000000000#, 16#0000000000000002#,
      16#C090C40000000000#, 16#0000000000000003#, 16#C090C1A8FF971811#,
      16#000FFFFFFFFFFFFF#, 16#C08FF00000000000#, 16#0010000000000000#,
      16#C08FF00000000000#, 16#3FF0000000000001#, 16#3CB71547652B82FD#,
      16#3FFFFFFFFFFFFFFF#, 16#3FEFFFFFFFFFFFFF#, 16#4008000000000000#,
      16#3FF95C01A39FBD68#, 16#4024000000000000#, 16#400A934F0979A371#,
      16#7E37E43C8800759C#, 16#408F24A09F1A8B89#, 16#3FE6666666666666#,
      16#BFE0776228967D13#, 16#3FE0000000000000#, 16#BFF0000000000000#,
      16#3FF0000000000000#, 16#0000000000000000#, 16#4000000000000000#,
      16#3FF0000000000000#, 16#7FEFFFFFFFFFFFFF#, 16#4090000000000000#,
      16#01A56E1FC2F8F359#, 16#C08F24A09F1A8B89#, 16#3FF8000000000000#,
      16#3FE2B803473F7AD1#, 16#3FB999999999999A#, 16#C00A934F0979A371#,
      16#4010000000000000#, 16#4000000000000000#, 16#4020000000000000#,
      16#4008000000000000#, 16#4030000000000000#, 16#4010000000000000#,
      16#3FD0000000000000#, 16#C000000000000000#, 16#4090000000000001#,
      16#4024000000000000#, 16#408FFFFFFFFFFFFE#, 16#4024000000000000#,
      16#3F50000000000001#, 16#C024000000000000#, 16#3F4FFFFFFFFFFFFE#,
      16#C024000000000000#, 16#3FF6A09E667F3BCD#, 16#3FE0000000000001#,
      16#3FEFFFFFFFFFFFFF#, 16#BCA71547652B82FE#);
   Bits_32 : constant Table_32 :=
     (16#00000001#, 16#C3150000#, 16#00000002#, 16#C3140000#, 16#00000003#,
      16#C3136A40#, 16#007FFFFF#, 16#C2FC0000#, 16#00800000#, 16#C2FC0000#,
      16#3F800001#, 16#3438AA3A#, 16#3FFFFFFF#, 16#3F7FFFFF#, 16#40400000#,
      16#3FCAE00D#, 16#41200000#, 16#40549A78#, 16#7149F2CA#, 16#42C750D1#,
      16#3F333333#, 16#BF03BB12#, 16#3F000000#, 16#BF800000#, 16#3F800000#,
      16#00000000#, 16#40000000#, 16#3F800000#, 16#7F7FFFFF#, 16#43000000#,
      16#0DA24260#, 16#C2C750D1#, 16#3FC00000#, 16#3F15C01A#, 16#3DCCCCCD#,
      16#C0549A78#, 16#40800000#, 16#40000000#, 16#41000000#, 16#40400000#,
      16#41800000#, 16#40800000#, 16#3E800000#, 16#C0000000#, 16#44800001#,
      16#41200000#, 16#447FFFFE#, 16#41200000#, 16#3A800001#, 16#C1200000#,
      16#3A7FFFFE#, 16#C1200000#, 16#3FB504F3#, 16#3F000000#, 16#3F7FFFFF#,
      16#B3B8AA3C#);

   procedure Check_Table (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Table (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for J in 1 .. Bits_64'Length / 2 loop
         Assert
           (Bits (Libm_Log2.Log2 (Value (Bits_64 (2 * J - 1))))
            = Bits_64 (2 * J),
            "Log2 row" & J'Image);
      end loop;
      for J in 1 .. Bits_32'Length / 2 loop
         Assert
           (Bits (Libm_Log2.Log2f (Value (Bits_32 (2 * J - 1))))
            = Bits_32 (2 * J),
            "Log2f row" & J'Image);
      end loop;
   end Check_Table;

   procedure Check_Powers (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Powers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for K in -1074 .. 1023 loop
         Assert
           (Libm_Log2.Log2 (IEEE_Float_64 (Long_Float'Scaling (1.0, K)))
            = IEEE_Float_64 (K),
            "Log2 power" & K'Image);
      end loop;
      for K in -149 .. 127 loop
         Assert
           (Libm_Log2.Log2f (IEEE_Float_32 (Float'Scaling (1.0, K)))
            = IEEE_Float_32 (K),
            "Log2f power" & K'Image);
      end loop;
   end Check_Powers;

   procedure Check_Special (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Special (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Libm_Log2;
      Inf_64 : constant IEEE_Float_64 := Value (16#7FF0_0000_0000_0000#);
      Inf_32 : constant IEEE_Float_32 := Value (16#7F80_0000#);
      Nan_64 : constant IEEE_Float_64 := Value (16#7FF8_0000_0000_0001#);
      Nan_32 : constant IEEE_Float_32 := Value (16#7FC0_0001#);
      Zero_N : constant IEEE_Float_64 := Value (16#8000_0000_0000_0000#);
      Zero_F : constant IEEE_Float_32 := Value (16#8000_0000#);
   begin
      Assert (Log2 (0.0) = -Inf_64 and then Log2 (Zero_N) = -Inf_64, "zero");
      Assert (Log2f (0.0) = -Inf_32 and then Log2f (Zero_F) = -Inf_32,
              "zero f");
      Assert (Log2 (-1.0) /= Log2 (-1.0) and then Log2 (-Inf_64) /= 0.0
              and then Log2 (-Inf_64) /= Log2 (-Inf_64), "negative");
      Assert (Log2f (-1.0) /= Log2f (-1.0)
              and then Log2f (-Inf_32) /= Log2f (-Inf_32), "negative f");
      Assert (Log2 (Inf_64) = Inf_64 and then Log2f (Inf_32) = Inf_32,
              "infinity");
      Assert (Log2 (Nan_64) /= Log2 (Nan_64)
              and then Log2f (Nan_32) /= Log2f (Nan_32), "nan");
      Assert (Log2 (1.0) = 0.0 and then Log2f (1.0) = 0.0, "one");
   end Check_Special;

   generic
      type Real is digits <>;
      Path : String;
      Want : Positive;
      Bisect_Total : Long_Long_Integer;
   procedure Check_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package R is new Ricemath_Roots.Generic_Roots (Real);
      package G is new Generic_Replay (Real, R, Path);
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
         function F (X : Real) return Real is (G.F (P, X));
         function Solve is new R.Brent (F);
      begin
         Result := Solve (C.A, C.B, O);
         Run := True;
      end Solver;
      function Bound (C : G.Case_Data) return G.Counter
      is (3 * G.Bisection_Bound (C));
      procedure Run is new G.Replay (Solver, Bound);
      Report : G.Report;
   begin
      Run (Report);
      Assert (Report.Rows = Want and then Report.Skipped = 0, "row counts");
      Assert (Report.Evaluations < Bisect_Total, "fewer than bisection");
      Ada.Text_IO.Put_Line
        ("Brent "
         & (if Real'Digits > 6 then "Long_Float" else "Float")
         & ": "
         & Report'Image);
   end Check_Replay;
   procedure Replay_Long_Float is new
     Check_Replay (Long_Float, "../tests/fixtures/problems.tsv", 204, 9492);
   procedure Replay_Float is new
     Check_Replay (Float, "../tests/fixtures/problems_f32.tsv", 193, 6156);

   Called : Boolean := False;
   Fixed  : Long_Float := 0.0;
   function Never (X : Long_Float) return Long_Float;
   function Never (X : Long_Float) return Long_Float is
   begin
      Called := True;
      return X;
   end Never;
   function Fixed_Value (X : Long_Float) return Long_Float;
   function Fixed_Value (X : Long_Float) return Long_Float
   is (Fixed);
   function Ends_Or_Fixed (X : Long_Float) return Long_Float;
   function Ends_Or_Fixed (X : Long_Float) return Long_Float
   is (if X = -1.0 or else X = 1.0 then X else Fixed);
   function Sq2 (X : Long_Float) return Long_Float
   is (X * X - 2.0);
   function Sq2_Float (X : Float) return Float
   is (X * X - 2.0);
   function Plus_One (X : Long_Float) return Long_Float
   is (X * X + 1.0);
   function Minus_One (X : Long_Float) return Long_Float
   is (X - 1.0);
   function Solve_Never is new LR.Brent (Never);
   function Solve_Fixed is new LR.Brent (Fixed_Value);
   function Solve_Ends is new LR.Brent (Ends_Or_Fixed);
   function Solve_Sq2 is new LR.Brent (Sq2);
   function Solve_Plus is new LR.Brent (Plus_One);
   function Solve_Minus is new LR.Brent (Minus_One);
   function Solve_Float is new Ricemath_Roots.Float_Roots.Brent (Sq2_Float);

   procedure Check_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      O : LR.Options := LR.Default_Options;
      Ends : constant array (1 .. 3) of Unsigned_64 :=
        (16#7FF8_0000_0000_0000#,
         16#7FF0_0000_0000_0000#,
         16#FFF0_0000_0000_0000#);
      procedure Reject (Expected : Invalid_Reason; A, B : Long_Float);
      procedure Reject (Expected : Invalid_Reason; A, B : Long_Float) is
         R : constant LR.Root_Outcome := Solve_Never (A, B, O);
      begin
         Assert
           (R.Status = Invalid_Input
            and then R.Error.Reason = Expected
            and then not Called,
            "invalid input evaluated");
      end Reject;
   begin
      for E of Ends loop
         Reject (Bad_Bracket, Wide (E), 1.0);
      end loop;
      O.Xtol := -1.0;
      Reject (Bad_Xtol, 0.0, 1.0);
      O := LR.Default_Options;
      O.Rtol := Wide (Ends (1));
      Reject (Bad_Rtol, 0.0, 1.0);
      O := LR.Default_Options;
      O.Max_Iter := 0;
      Reject (Bad_Max_Iter, 0.0, 1.0);
   end Check_Invalid;

   procedure Check_Errors (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : LR.Root_Outcome := Solve_Plus (1.0, -1.0);
   begin
      Assert
        (R.Status = No_Sign_Change
         and then R.Error.Lo = -1.0
         and then R.Error.Hi = 1.0,
         "no sign change");
      for Pattern of Table_64'(16#7FF8_0000_0000_0000#,
                               16#7FF0_0000_0000_0000#,
                               16#FFF0_0000_0000_0000#)
      loop
         Fixed := Wide (Pattern);
         R := Solve_Fixed (-1.0, 1.0);
         Assert
           (R.Status = Non_Finite_Value and then R.Error.X = -1.0,
            "non-finite at the end");
         R := Solve_Ends (-1.0, 1.0);
         Assert
           (R.Status = Non_Finite_Value and then R.Error.X = 0.0,
            "non-finite inside");
      end loop;
   end Check_Errors;

   procedure Check_Limit (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Limit (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      O : LR.Options := LR.Default_Options;
      R : LR.Root_Outcome;
   begin
      O.Max_Iter := 1;
      R := Solve_Sq2 (0.0, 2.0, O);
      Assert (R.Status = Iteration_Limit, "iteration limit");
      Assert (R.Error.Iterations = 1 and then R.Error.Evaluations = 3,
              "limit counts");
      Assert
        (R.Error.Last_Lo <= R.Error.Best
         and then R.Error.Best <= R.Error.Last_Hi
         and then Sq2 (R.Error.Last_Lo) * Sq2 (R.Error.Last_Hi) < 0.0,
         "limit bracket");
   end Check_Limit;

   procedure Check_Zeros (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Zeros (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      type Case_Row is record
         A, B  : Long_Float;
         Calls : Unsigned_32;
      end record;
      type Case_Rows is array (1 .. 4) of Case_Row;
      Rows : constant Case_Rows :=
        ((1.0, 5.0, 1), (-2.0, 1.0, 2), (5.0, 1.0, 1), (0.0, 2.0, 3));
      R : LR.Root_Outcome;
   begin
      for C of Rows loop
         R := Solve_Minus (C.A, C.B);
         Assert
           (R.Status = Ok
            and then R.Root.Root = 1.0
            and then R.Root.Stop = Exact_Zero
            and then R.Root.Evaluations = C.Calls
            and then (C.Calls = 3 or else R.Root.Value = 0.0),
            "exact zero");
      end loop;
      declare
         F : constant Float_Roots.Root_Outcome := Solve_Float (2.0, 0.0);
      begin
         Assert
           (F.Status = Ok
            and then abs (F.Root.Root - 1.41421356) <= 4.0 * Float'Epsilon,
            "reversed Float");
      end;
   end Check_Zeros;

   procedure Check_No_Progress (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_No_Progress (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant LR.Root_Outcome := Solve_Sq2 (1.0, 2.0, (0.0, 0.0, 2000));
   begin
      Assert
        (R.Status = Ok
         and then R.Root.Stop = No_Progress
         and then R.Root.Hi = Long_Float'Succ (R.Root.Lo)
         and then R.Root.Evaluations = R.Root.Iterations + 2,
         "adjacent floats");
   end Check_No_Progress;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("libm log2 port and Brent");
   end Name;
   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Table'Access, "Log2_Table");
      Register_Routine (T, Check_Powers'Access, "Log2_Powers");
      Register_Routine (T, Check_Special'Access, "Log2_Special_Cases");
      Register_Routine
        (T, Replay_Long_Float'Access, "Brent_Replay_Long_Float");
      Register_Routine (T, Replay_Float'Access, "Brent_Replay_Float");
      Register_Routine
        (T, Check_Invalid'Access, "Rejects_Invalid_Inputs_Before_Evaluation");
      Register_Routine
        (T, Check_Errors'Access, "Reports_Sign_And_Nonfinite_Errors");
      Register_Routine
        (T, Check_Limit'Access, "Reports_Iteration_Limit_With_Counts");
      Register_Routine
        (T, Check_Zeros'Access, "Handles_Reversed_Brackets_And_Exact_Zeros");
      Register_Routine
        (T, Check_No_Progress'Access, "Zero_Tolerances_Stop_At_Adjacent");
   end Register_Tests;
end Test_Brent;
