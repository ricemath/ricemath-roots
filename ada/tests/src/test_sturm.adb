with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Roots.Sturm;
package body Test_Sturm with SPARK_Mode => Off is
   --  Tests read the fixture file of the Rust test (tests/sturm.rs).
   use Ricemath_Roots.Sturm;
   Path : constant String := "../tests/fixtures_sturm/sturm.tsv";
   Epsilon : constant Long_Float := 2.0 ** (-52);
   type Rows_Seen is record
      Rows, Exact, Isolated : Natural := 0;
   end record;

   function Part (S : String; Sep : Character; N : Positive) return String;
   function Parts (S : String; Sep : Character) return Natural;
   procedure Check_Intervals
     (Id : String; C : Coefficients; Field : String; Seen : in out Rows_Seen);
   procedure Check_Roots
     (Id : String; C : Coefficients; Want : Natural; Roots : String;
      Well : Boolean; Seen : in out Rows_Seen);
   procedure Check_Fixture (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Hand (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class);
   function Count (C : Coefficients) return Outcome;
   function Ints (S : String) return Coefficients;

   procedure Check_Fixture (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File  : Ada.Text_IO.File_Type;
      Seen  : Rows_Seen;
      First : Boolean := True;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line /= "" and then Line (Line'First) /= '#' then
               if First then
                  First := False;
               else
                  declare
                     Id : constant String := Part (Line, ASCII.HT, 1);
                     C  : constant Coefficients :=
                       Ints (Part (Line, ASCII.HT, 3));
                     R  : constant Outcome := Count (C);
                  begin
                     Seen.Rows := Seen.Rows + 1;
                     Assert (R.Status = Overflow
                             or else (R.Status = Ok
                                      and then R.Count = Natural'Value
                                        (Part (Line, ASCII.HT, 4))),
                             "count of " & Id);
                     if R.Status = Ok then
                        Seen.Exact := Seen.Exact + 1;
                     end if;
                     Check_Intervals (Id, C, Part (Line, ASCII.HT, 6), Seen);
                     Check_Roots
                       (Id, C, Natural'Value (Part (Line, ASCII.HT, 4)),
                        Part (Line, ASCII.HT, 5),
                        Part (Line, ASCII.HT, 7) = "1", Seen);
                  end;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen.Rows = 100, "100 rows");
      Assert (Seen.Exact >= 80, "at least 80 exact counts");
      Assert (Seen.Isolated >= 50, "at least 50 rows isolated");
   end Check_Fixture;

   procedure Check_Hand (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R   : Outcome;
      Seq : Sequence;
      Out_P : Int128_Array (0 .. 3);
      Rr  : Refined_Array (1 .. 3);
   begin
      Count_Real_Roots ([-2, 0, 1], R);
      Assert (R.Status = Ok and then R.Count = 2, "x^2 - 2");
      Count_Real_Roots_In ([-2, 0, 1], 0, 1, 2, 1, R);
      Assert (R.Status = Ok and then R.Count = 1, "(0, 2]");
      Count_Real_Roots ([1, -3, 0, 1], R);
      Assert (R.Count = 3, "x^3 - 3x + 1");
      Count_Real_Roots ([2, -3, 0, 1], R);
      Assert (R.Count = 2, "double root");
      Count_Positive_Roots ([1, -3, 0, 1], R);
      Assert (R.Count = 2, "positive");
      Count_Negative_Roots ([1, -3, 0, 1], R);
      Assert (R.Count = 1, "negative");
      Count_Positive_Roots ([0, -1, 0, 1], R);
      Assert (R.Count = 1, "positive, root at 0");
      Count_Negative_Roots ([0, -1, 0, 1], R);
      Assert (R.Count = 1, "negative, root at 0");
      Count_Real_Roots_Rational ([-1, 0, 1], [4, 1, 1], R);
      Assert (R.Count = 2, "rational");
      Count_Real_Roots_In_Rational ([-1, 0, 1], [4, 1, 1], 0, 1, 1, 1, R);
      Assert (R.Count = 1, "rational in");
      Has_Multiple_Root ([2, -3, 0, 1], R);
      Assert (R.Flag, "multiple root");
      Has_Multiple_Root ([1, -3, 0, 1], R);
      Assert (not R.Flag, "no multiple root");
      Square_Free_Part ([2, -3, 0, 1], Out_P, R);
      Assert (R.Count = 2 and then Out_P (0) = -2 and then Out_P (1) = 1
              and then Out_P (2) = 1, "square free part");
      Sturm_Sequence ([1, -3, 0, 1], Seq, R);
      Assert (R.Count = 4 and then Seq (1) (0) = -1 and then Seq (1) (2) = 1
              and then Seq (2) (1) = 2 and then Seq (3) (0) > 0, "sequence");
      Root_Bound ([1, -3, 0, 1], R);
      Assert (R.Value = 4.0, "bound");
      Assert (Sign_Changes ([1, -3, 0, 1]) = 2, "Descartes");
      Real_Roots ([-3, 10, -9, 2], Rr, R);
      Assert (R.Count = 3 and then Rr (1).Root = 0.5 and then Rr (2).Root = 1.0
              and then Rr (3).Root = 3.0, "dyadic roots");
   end Check_Hand;

   procedure Check_Intervals
     (Id : String; C : Coefficients; Field : String; Seen : in out Rows_Seen);
   procedure Check_Intervals
     (Id : String; C : Coefficients; Field : String; Seen : in out Rows_Seen)
   is
      R : Outcome;
   begin
      for K in 1 .. Parts (Field, ';') loop
         declare
            Item : constant String := Part (Field, ';', K);
            Ends : constant String := Part (Item, ':', 1);
            A    : constant String := Part (Ends, ',', 1);
            B    : constant String := Part (Ends, ',', 2);
         begin
            Count_Real_Roots_In
              (C,
               Long_Long_Integer'Value (Part (A, '/', 1)),
               Long_Long_Integer'Value (Part (A, '/', 2)),
               Long_Long_Integer'Value (Part (B, '/', 1)),
               Long_Long_Integer'Value (Part (B, '/', 2)),
               R);
            Assert (R.Status = Overflow
                    or else (R.Status = Ok
                             and then R.Count
                                      = Natural'Value (Part (Item, ':', 2))),
                    "interval count of " & Id);
            Seen.Exact := Seen.Exact + 0;
         end;
      end loop;
   end Check_Intervals;

   procedure Check_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R    : Outcome;
      Big  : constant Coefficients (0 .. 31) := [others => 1];
      Tiny : Interval_Array (1 .. 1);
      Rr   : Refined_Array (1 .. 2);
      P    : Coefficients (0 .. 30) := [others => 0];
      Iv   : Interval_Array (1 .. 1) := [(0.0, 2.0)];
   begin
      Count_Real_Roots ([0, 0, 0], R);
      Assert (R.Status = Invalid_Input and then R.Reason = Zero_Polynomial,
              "zero polynomial");
      Count_Real_Roots (Big, R);
      Assert (R.Status = Invalid_Input and then R.Reason = Degree_Above_30,
              "degree above 30");
      Count_Real_Roots_In ([-2, 0, 1], 2, 1, 1, 1, R);
      Assert (R.Status = Invalid_Input and then R.Reason = A_Not_Below_B,
              "a >= b");
      Count_Real_Roots_In ([-2, 0, 1], 0, 0, 1, 1, R);
      Assert (R.Reason = Zero_Denominator, "zero denominator");
      Count_Real_Roots_Rational ([1, 1], [1], R);
      Assert (R.Reason = Lengths_Differ, "lengths");
      Isolate_Real_Roots ([-2, 0, 1], Tiny, R);
      Assert (R.Reason = Output_Too_Short, "output too short");
      Refine_Real_Roots ([-2, 0, 1], Iv, -1.0, Rr, R);
      Assert (R.Reason = Bad_Tolerance, "negative tolerance");
      Iv := [(2.0, 3.0)];
      Refine_Real_Roots ([-2, 0, 1], Iv, 0.0, Rr, R);
      Assert (R.Reason = No_Sign_Change, "no sign change");
      Root_Bound ([1 .. 0 => 0], R);
      Assert (R.Reason = Empty_Polynomial, "empty polynomial");
      P (30) := 1;
      P (0) := -1;
      Count_Real_Roots_In (P, 0, 1, Long_Long_Integer'Last, 1, R);
      Assert (R.Status = Overflow, "overflow is a status");
   end Check_Invalid;

   procedure Check_Roots
     (Id : String; C : Coefficients; Want : Natural; Roots : String;
      Well : Boolean; Seen : in out Rows_Seen);
   procedure Check_Roots
     (Id : String; C : Coefficients; Want : Natural; Roots : String;
      Well : Boolean; Seen : in out Rows_Seen)
   is
      Iv  : Interval_Array (1 .. Max_Degree);
      Out_R : Refined_Array (1 .. Max_Degree);
      R   : Outcome;
      X   : Long_Float;
      Y   : Long_Float;
      Sep : Long_Float;
      Inside : Natural;
   begin
      Isolate_Real_Roots (C, Iv, R);
      if R.Status = Ok then
         Seen.Isolated := Seen.Isolated + 1;
         Assert (R.Count = Want, "interval count " & Id);
         for K in 1 .. R.Count loop
            Inside := 0;
            for J in 1 .. Parts (Roots, ';') loop
               X := Long_Float'Value (Part (Roots, ';', J));
               if (Iv (K).Lo < X and then X <= Iv (K).Hi)
                 or else (Iv (K).Lo = Iv (K).Hi and then X = Iv (K).Lo)
               then
                  Inside := Inside + 1;
               end if;
            end loop;
            Assert (Inside = 1, "one root in interval of " & Id);
            Assert (K = 1 or else Iv (K - 1).Hi <= Iv (K).Lo,
                    "order of " & Id);
         end loop;
         Real_Roots (C, Out_R, R);
         Assert (R.Status = Ok and then R.Count = Want, "real roots " & Id);
         for J in 1 .. Parts (Roots, ';') loop
            X := Long_Float'Value (Part (Roots, ';', J));
            Sep := Long_Float'Last;
            for K in 1 .. Parts (Roots, ';') loop
               Y := Long_Float'Value (Part (Roots, ';', K));
               if Y /= X then
                  Sep := Long_Float'Min (Sep, abs (Y - X));
               end if;
            end loop;
            if Well and then Sep >= 1.0 then
               Assert (abs (Out_R (J).Root - X)
                       <= 4.0 * Long_Float'Max
                              (Epsilon * Long_Float'Max
                                 (abs X, Long_Float'Model_Small),
                               1.0e-300),
                       "4 ulp of " & Id);
            end if;
         end loop;
      else
         Assert (R.Status = Overflow, "isolation of " & Id);
      end if;
   end Check_Roots;

   function Count (C : Coefficients) return Outcome is
      R : Outcome;
   begin
      Count_Real_Roots (C, R);
      return R;
   end Count;

   function Ints (S : String) return Coefficients is
      R : Coefficients (0 .. Parts (S, ',') - 1);
   begin
      for I in R'Range loop
         R (I) := Long_Long_Integer'Value (Part (S, ',', I + 1));
      end loop;
      return R;
   end Ints;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("real root count and isolation");
   end Name;

   --  The N-th part of S split at Sep (1 is the first); empty when absent.
   function Part (S : String; Sep : Character; N : Positive) return String;
   function Part (S : String; Sep : Character; N : Positive) return String is
      First : Positive := S'First;
      Stop  : Natural;
   begin
      for K in 2 .. N loop
         Stop := Ada.Strings.Fixed.Index (S, String'(1 => Sep), First);
         First := (if Stop = 0 then S'Last + 1 else Stop + 1);
      end loop;
      Stop := (if First > S'Last then 0
               else Ada.Strings.Fixed.Index (S, String'(1 => Sep), First));
      return (if First > S'Last then ""
              elsif Stop = 0 then S (First .. S'Last)
              else S (First .. Stop - 1));
   end Part;

   function Parts (S : String; Sep : Character) return Natural;
   function Parts (S : String; Sep : Character) return Natural is
      N : Natural := (if S = "" then 0 else 1);
   begin
      for C of S loop
         if C = Sep then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Parts;

   overriding procedure Register_Tests (T : in out Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Check_Hand'Access, "hand cases");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Check_Fixture'Access, "reference rows of tests/fixtures_sturm");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Check_Invalid'Access, "invalid input and overflow");
   end Register_Tests;
end Test_Sturm;
