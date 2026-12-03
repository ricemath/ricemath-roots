with AUnit.Assertions; use AUnit.Assertions;
with Interfaces;
with Ricemath_Roots.Float_Roots;
with Ricemath_Roots.Long_Float_Roots;
package body Test_Bisect with SPARK_Mode => Off is
   --  Tests exercise free floating inputs and stateful callbacks.
   use Ricemath_Roots;
   use type Interfaces.Unsigned_32;
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Square (X : Long_Float) return Long_Float is (X * X - 2.0);
      function Solve is new Long_Float_Roots.Bisect (Square);
      R : constant Long_Float_Roots.Root_Outcome := Solve (0.0, 2.0);
   begin
      Assert (R.Status = Ok and then R.Root.Stop = Tolerance, "sqrt stop");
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
