with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Catalog;
with Fixtures;
with Generic_Replay;
with Ricemath_Roots.Generic_Roots;
package body Test_Replay with SPARK_Mode => Off is
   --  AUnit checks use stateful callbacks and fixture I/O.
   generic
      Derivatives : Boolean;
   procedure Check_Catalog (T : in out AUnit.Test_Cases.Test_Case'Class);
   generic
      type Real is digits <>;
      Path : String;
      Want : Positive;
   procedure Check_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Catalog (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package R is new Ricemath_Roots.Generic_Roots (Long_Float);
      package G is new Generic_Replay (Long_Float, R,
                                      "../tests/fixtures/problems.tsv");
      Checked : Natural := 0;
      type Fractions is array (1 .. 3) of Long_Float;
      procedure Visit (C : G.Case_Data);
      procedure Visit (C : G.Case_Data) is
         Has : Boolean;
         V, D, DD : Long_Float;
         P : G.Probe := (C.P, 0);
         Id : constant String := Fixtures.Text.To_String (C.Row.Id);
      begin
         if not Derivatives then
            Assert (Catalog.Known (Fixtures.Text.To_String (C.Row.Family))
              and then Catalog.F (C.P, C.A) * Catalog.F (C.P, C.B) <= 0.0
              and then (not C.Row.Has_X0 or else C.X0 in C.A .. C.B), Id);
            return;
         end if;
         for T of Fractions'(0.3, 0.5, 0.7) loop
            declare
               X : constant Long_Float := C.A + T * (C.B - C.A);
               H : constant Long_Float := 1.0e-6 * Long_Float'Max (abs X, 1.0);
               D1 : constant Long_Float := Catalog.D1 (C.P, X, Has);
            begin
               if Has then
                  G.D2 (P, X, V, D, DD);
                  Assert (V = Catalog.F (C.P, X) and then D = D1, Id);
                  Assert (abs ((Catalog.F (C.P, X + H) -
                    Catalog.F (C.P, X - H)) / (2.0 * H) - D) <=
                    1.0e-5 * Long_Float'Max (abs D, 1.0), Id & ": d1");
                  Assert (abs ((Catalog.D1 (C.P, X + H, Has) -
                    Catalog.D1 (C.P, X - H, Has)) / (2.0 * H) - DD) <=
                    1.0e-5 * Long_Float'Max (abs DD, 1.0), Id & ": d2");
                  Checked := Checked + 1;
               end if;
            end;
         end loop;
         Assert (Natural (P.Calls) = 3 or else P.Calls = 0, Id & ": probe");
      end Visit;
      procedure Read_All is new G.Read_Rows (Visit);
      use type G.Counter;
   begin
      Read_All;
      Assert (not Derivatives or else Checked > 400, "derivative coverage");
   end Check_Catalog;
   procedure Check_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package R is new Ricemath_Roots.Generic_Roots (Real);
      package G is new Generic_Replay (Real, R, Path);
      procedure Solver (C : G.Case_Data; P : in out G.Probe; O : R.Options;
                        Result : out R.Root_Outcome; Run : out Boolean);
      procedure Solver (C : G.Case_Data; P : in out G.Probe; O : R.Options;
                        Result : out R.Root_Outcome; Run : out Boolean) is
         function F (X : Real) return Real is (G.F (P, X));
         function Solve is new R.Bisect (F);
         Bad : R.Root_Info;
      begin
         Result := Solve (C.A, C.B, O);
         Run := True;
         if Result.Status = Ricemath_Roots.Ok then
            Bad := Result.Root;
            Bad.Root := Real'Adjacent (Bad.Hi, Real'Last);
            Assert (G.Check (C, O, Bad) = "P: root outside finite bracket",
                    "outside bracket accepted");
            Bad := Result.Root;
            Bad.Value := (if Bad.Value = 0.0 then 1.0 else -Bad.Value);
            Assert (G.Check (C, O, Bad) = "P: value differs from f(root)",
                    "wrong value accepted");
         end if;
      end Solver;
      procedure Run is new G.Replay (Solver, G.Bisection_Bound);
      Report : G.Report;
      use type Ricemath_Roots.Status_Kind;
   begin
      Run (Report);
      Assert (Report.Rows = Want and then Report.Skipped = 0, "row counts");
      Ada.Text_IO.Put_Line ("Bisect " & Real'Digits'Image & ": " & Report'Image);
   end Check_Replay;
   procedure Catalog_Derivatives is new Check_Catalog (True);
   procedure Catalog_Values_At_Bracket_Ends is new Check_Catalog (False);
   procedure Bisect_Replay_Long_Float is new Check_Replay
     (Long_Float, "../tests/fixtures/problems.tsv", 204);
   procedure Bisect_Replay_Float is new Check_Replay
     (Float, "../tests/fixtures/problems_f32.tsv", 193);
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("catalog and fixture replay");
   end Name;
   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Catalog_Values_At_Bracket_Ends'Access,
                        "Catalog_Values_At_Bracket_Ends");
      Register_Routine (T, Catalog_Derivatives'Access, "Catalog_Derivatives");
      Register_Routine (T, Bisect_Replay_Long_Float'Access,
                        "Bisect_Replay_Long_Float");
      Register_Routine (T, Bisect_Replay_Float'Access, "Bisect_Replay_Float");
   end Register_Tests;
end Test_Replay;
