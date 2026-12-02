with Test_Options;
package body Roots_Suite with SPARK_Mode => Off is
   --  AUnit allocates the test suite.
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Test_Options.Test);
      return Result;
   end Suite;
end Roots_Suite;
