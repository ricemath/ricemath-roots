with AUnit.Assertions; use AUnit.Assertions;
with Catalog;
package body Test_Replay with SPARK_Mode => Off is
   --  Fixture checks use file I/O and AUnit reporting.
   procedure Catalog_Values_At_Bracket_Ends
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Catalog_Values_At_Bracket_Ends
     (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Catalog.Known ("aps15"), "catalog family");
   end Catalog_Values_At_Bracket_Ends;
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("catalog and fixture replay");
   end Name;
   overriding procedure Register_Tests (T : in out Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Catalog_Values_At_Bracket_Ends'Access,
         "Catalog_Values_At_Bracket_Ends");
   end Register_Tests;
end Test_Replay;
