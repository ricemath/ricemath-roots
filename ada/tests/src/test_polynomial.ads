with AUnit.Test_Cases;
package Test_Polynomial with SPARK_Mode => Off is
   --  AUnit registration uses access values and external state.
   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Test) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Test);
end Test_Polynomial;
