with AUnit.Assertions; use AUnit.Assertions;
with Interfaces;
with Ricemath_Roots.Generic_Roots;
with Ricemath_Roots.Generic_Roots.Test_Support;
with Ricemath_Roots.Float_Roots;
with Ricemath_Roots.Long_Float_Roots;
package body Test_Bisect with SPARK_Mode => Off is
   --  Tests exercise free floating inputs and stateful callbacks.
   use Ricemath_Roots;
   use type Interfaces.Unsigned_32;
   generic
      type Real is digits <>;
      with package Roots is new Generic_Roots (Real);
   procedure Check;
   procedure Check is
      package Checks is new Roots.Test_Support;
   begin
      Checks.Check;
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
