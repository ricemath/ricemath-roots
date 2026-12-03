with AUnit.Test_Cases;
package Test_Replay with SPARK_Mode => Off is -- Test I/O.
   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Test) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Test);
end Test_Replay;
