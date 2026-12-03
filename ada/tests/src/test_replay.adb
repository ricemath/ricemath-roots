with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Catalog;
with Generic_Replay;
with Ricemath_Roots.Float_Roots;
with Ricemath_Roots.Long_Float_Roots;
package body Test_Replay with SPARK_Mode => Off is
   --  Fixture checks use file I/O and AUnit reporting.
   package L is new Generic_Replay
     (Long_Float, Ricemath_Roots.Long_Float_Roots,
      "../tests/fixtures/problems.tsv");
   package S is new Generic_Replay
     (Float, Ricemath_Roots.Float_Roots, "../tests/fixtures/problems_f32.tsv");
   procedure Check_Test (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Derivatives (C : L.Case_Data);
   procedure Ends (C : L.Case_Data);
   procedure Solve_Long (C : L.Case_Data; P : in out L.Probe;
      O : Ricemath_Roots.Long_Float_Roots.Options;
      Result : out Ricemath_Roots.Long_Float_Roots.Root_Outcome;
      Run : out Boolean);
   procedure Solve_Short (C : S.Case_Data; P : in out S.Probe;
      O : Ricemath_Roots.Float_Roots.Options;
      Result : out Ricemath_Roots.Float_Roots.Root_Outcome;
      Run : out Boolean);
   type Long_Float_Array is array (Positive range <>) of Long_Float;
   Checked : Natural;
   procedure Read_Ends is new L.Read_Rows (Ends);
   procedure Read_Derivatives is new L.Read_Rows (Derivatives);
   procedure Replay_Long is new L.Replay (Solve_Long, L.Bisection_Bound);
   procedure Replay_Short is new S.Replay (Solve_Short, S.Bisection_Bound);
   procedure Check_Test (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      LR : L.Report;
      SR : S.Report;
   begin
      Read_Ends;
      Checked := 0;
      Read_Derivatives;
      Assert (Checked > 400, "derivative coverage");
      Replay_Long (LR);
      Replay_Short (SR);
      Assert (LR.Rows = 204 and then LR.Skipped = 0, "Long_Float rows");
      Assert (SR.Rows = 193 and then SR.Skipped = 0, "Float rows");
      Ada.Text_IO.Put_Line ("Bisect Long_Float: " & LR'Image);
      Ada.Text_IO.Put_Line ("Bisect Float: " & SR'Image);
   end Check_Test;
   procedure Derivatives (C : L.Case_Data) is
      Has : Boolean;
      V, D, DD : Long_Float;
      P : L.Probe := (C.P, 0);
   begin
      for T of Long_Float_Array'(0.3, 0.5, 0.7) loop
         declare
            X : constant Long_Float := C.A + T * (C.B - C.A);
            H : constant Long_Float := 1.0e-6 * Long_Float'Max (abs X, 1.0);
            D1 : constant Long_Float := Catalog.D1 (C.P, X, Has);
         begin
            if Has then
               L.D2 (P, X, V, D, DD);
               Assert (D = D1 and then V = Catalog.F (C.P, X), "probe");
               Assert (abs ((Catalog.F (C.P, X + H) -
                 Catalog.F (C.P, X - H)) / (2.0 * H) - D) <=
                 1.0e-5 * Long_Float'Max (abs D, 1.0), "first derivative");
               Assert (abs ((Catalog.D1 (C.P, X + H, Has) -
                 Catalog.D1 (C.P, X - H, Has)) / (2.0 * H) - DD) <=
                 1.0e-5 * Long_Float'Max (abs DD, 1.0), "second derivative");
               Checked := Checked + 1;
            end if;
         end;
      end loop;
   end Derivatives;
   procedure Ends (C : L.Case_Data) is
   begin
      Assert (Catalog.Known (Ada.Strings.Unbounded.To_String (C.Family))
              and then Catalog.F (C.P, C.A) * Catalog.F (C.P, C.B) <= 0.0
              and then (not C.Has_X0 or else C.X0 in C.A .. C.B),
              Ada.Strings.Unbounded.To_String (C.Id) & ": bracket or x0");
   end Ends;
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("catalog and fixture replay");
   end Name;
   overriding procedure Register_Tests (T : in out Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Check_Test'Access, "catalog and replay");
   end Register_Tests;
   procedure Solve_Long (C : L.Case_Data; P : in out L.Probe;
      O : Ricemath_Roots.Long_Float_Roots.Options;
      Result : out Ricemath_Roots.Long_Float_Roots.Root_Outcome;
      Run : out Boolean) is
      function F (X : Long_Float) return Long_Float is (L.F (P, X));
      function Solve is new Ricemath_Roots.Long_Float_Roots.Bisect (F);
   begin
      Result := Solve (C.A, C.B, O);
      Run := True;
   end Solve_Long;
   procedure Solve_Short (C : S.Case_Data; P : in out S.Probe;
      O : Ricemath_Roots.Float_Roots.Options;
      Result : out Ricemath_Roots.Float_Roots.Root_Outcome;
      Run : out Boolean) is
      function F (X : Float) return Float is (S.F (P, X));
      function Solve is new Ricemath_Roots.Float_Roots.Bisect (F);
   begin
      Result := Solve (C.A, C.B, O);
      Run := True;
   end Solve_Short;
end Test_Replay;
