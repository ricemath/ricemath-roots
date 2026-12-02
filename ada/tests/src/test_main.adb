with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with Roots_Suite;
procedure Test_Main with SPARK_Mode => Off is
   --  AUnit reporting and process status use external state.
   use type AUnit.Status;
   function Run is new AUnit.Run.Test_Runner_With_Status (Roots_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) = AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Success);
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Main;
