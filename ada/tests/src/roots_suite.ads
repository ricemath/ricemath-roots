with AUnit.Test_Suites;
package Roots_Suite with SPARK_Mode => Off is
   --  AUnit allocates the test suite.
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Roots_Suite;
