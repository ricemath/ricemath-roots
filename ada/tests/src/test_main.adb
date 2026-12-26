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
with AUnit.Test_Cases;
package Test_Options with SPARK_Mode => Off is
   --  AUnit registration uses access values and external state.
   type Test is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Test) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Test);
end Test_Options;

with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions; use AUnit.Assertions;
with Interfaces;
with Ricemath_Roots.Float_Roots;
with Ricemath_Roots.Generic_Roots;
with Ricemath_Roots.Long_Float_Roots;
package body Test_Options with SPARK_Mode => Off is
   --  Tests exercise non-finite arithmetic and AUnit I/O.
   use Ricemath_Roots;
   use type Interfaces.Unsigned_32;
   type Bit_Patterns is array (Positive range <>) of
     Interfaces.Unsigned_32;
   function As_Float is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_32, Float);
   generic
      type Real is digits <>;
      with package Roots is new Generic_Roots (Real);
   procedure Check;
   procedure Check is
      use Roots;
      O : Options := Default_Options;
      X : constant Long_Float := 2.0e-12;
      E : constant Real := Real'Model_Epsilon;
      procedure Reject (Expected : Invalid_Reason);
      procedure Reject (Expected : Invalid_Reason) is
         V : constant Validation_Result := Validate (O);
      begin
         Assert (not V.Valid and then V.Reason = Expected, "bad field");
      end Reject;
   begin
      Assert (E = 2.0 ** (-52) or else E = 2.0 ** (-23), "epsilon");
      Assert (Validate (O).Valid, "valid defaults");
      Assert (O.Xtol = Real (X) and then O.Rtol = 4.0 * E
              and then O.Max_Iter = 100, "defaults");
      Assert (Tolerance (O, -2.0) = Real (X) + 8.0 * E, "tolerance");
      O := (0.25, 0.0, 100);
      Assert (Converged (O, 1.0, 1.25, 1.0), "width boundary");
      Assert (Converged (O, 1.25, 1.0, 1.0), "reverse width");
      Assert (not Converged (O, 1.0, 1.5, 1.0), "wide bracket");
      O := (0.0, 0.0, 1);
      Assert (Validate (O).Valid, "zero tolerances");
      Assert (Converged (O, 1.0, 1.0, 1.0), "zero width");
      O := (-1.0, -1.0, 0);
      Reject (Bad_Xtol);
      O.Xtol := 0.0;
      Reject (Bad_Rtol);
      O := Default_Options;
      O.Rtol := -1.0;
      Reject (Bad_Rtol);
      O := Default_Options;
      O.Max_Iter := 0;
      Reject (Bad_Max_Iter);
      for Bits of Bit_Patterns'(16#7FC0_0000#,
                               16#7F80_0000#,
                               16#FF80_0000#)
      loop
         O := Default_Options;
         O.Xtol := Real (As_Float (Bits));
         Reject (Bad_Xtol);
         O := Default_Options;
         O.Rtol := Real (As_Float (Bits));
         Reject (Bad_Rtol);
      end loop;
   end Check;
   procedure Check_Float is new Check (Float, Float_Roots);
   procedure Check_Long is new Check (Long_Float, Long_Float_Roots);
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Check_Stop (S : Stop_Reason; Code : Positive);
      procedure Check_Stop (S : Stop_Reason; Code : Positive) is
      begin
         Assert (Stop_Reason'Pos (S) + 1 = Code, "C stop codes");
      end Check_Stop;
      File : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line = "version = """ & Version & """" then
               Found := True;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "version matches Cargo.toml");
      Check_Float;
      Check_Long;
      Assert (Text (Bad_Xtol) = "xtol must be finite and at least 0"
              and then Text (Bad_Rtol) = "rtol must be finite and at least 0"
              and then Text (Bad_Max_Iter) = "max_iter must be at least 1"
              and then Text (Bad_Factor) =
                "factor must be finite and greater than one"
              and then Text (Bad_Expansion) =
                "the expanded bracket ends must be finite"
              and then Text (Bad_Start) =
                "x0 must be finite and inside the bracket"
              and then Text (Bad_Bracket) =
                "the bracket ends must be finite", "Rust reasons");
      Check_Stop (Exact_Zero, 1);
      Check_Stop (Tolerance, 2);
      Check_Stop (No_Progress, 3);
   end Check_All;
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("shared options, Float and Long_Float");
   end Name;
   overriding procedure Register_Tests (T : in out Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Check_All'Access, "options and shared types");
   end Register_Tests;
end Test_Options;

with AUnit.Test_Suites;
package Roots_Suite with SPARK_Mode => Off is
   --  AUnit allocates the test suite.
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Roots_Suite;

with AUnit.Test_Cases;
with Test_Replay;
with Test_Bisect;
with Test_Errors;
with Test_Options;
with Test_Brent;
with Test_Ridders_Chandrupatla;
with Test_ITP_TOMS748;
with Test_Newton_Bracket;
with Test_Docs;
with Test_Systems;
with Test_Polynomial;
with Test_Sturm;
package body Roots_Suite with SPARK_Mode => Off is
   --  AUnit allocates the test suite.
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Replay_Test : constant AUnit.Test_Cases.Test_Case_Access :=
        new Test_Replay.Test;
      Options_Test : constant AUnit.Test_Cases.Test_Case_Access :=
        new Test_Options.Test;
      Bisect_Test : constant AUnit.Test_Cases.Test_Case_Access :=
        new Test_Bisect.Test;
      Errors_Test : constant AUnit.Test_Cases.Test_Case_Access :=
        new Test_Errors.Test;
      Brent_Test : constant AUnit.Test_Cases.Test_Case_Access :=
        new Test_Brent.Test;
   begin
      Result.Add_Test (Replay_Test);
      Result.Add_Test (Options_Test);
      Result.Add_Test (Bisect_Test);
      Result.Add_Test (Errors_Test);
      Result.Add_Test (Brent_Test);
      Result.Add_Test
        (AUnit.Test_Cases.Test_Case_Access'
           (new Test_Ridders_Chandrupatla.Test));
      Result.Add_Test
        (AUnit.Test_Cases.Test_Case_Access'(new Test_ITP_TOMS748.Test));
      Result.Add_Test
        (AUnit.Test_Cases.Test_Case_Access'(new Test_Newton_Bracket.Test));
      Result.Add_Test (AUnit.Test_Cases.Test_Case_Access'(new Test_Docs.Test));
      Result.Add_Test
        (AUnit.Test_Cases.Test_Case_Access'(new Test_Systems.Test));
      Result.Add_Test
        (AUnit.Test_Cases.Test_Case_Access'(new Test_Polynomial.Test));
      Result.Add_Test
        (AUnit.Test_Cases.Test_Case_Access'(new Test_Sturm.Test));
      return Result;
   end Suite;
end Roots_Suite;
