with Ada.Characters.Latin_1;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with GNAT.Expect;
with GNAT.OS_Lib;
package body Test_Docs with SPARK_Mode => Off is
   --  Document checks use file I/O and run the compiled example.
   use Ada.Strings.Fixed;
   use Ada.Strings.Unbounded;
   LF : constant Character := Ada.Characters.Latin_1.LF;

   function Read_Text (Path : String) return String;

   procedure Docs_Hold_The_Example
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Docs_Hold_The_Example
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Doc : constant String := Read_Text ("../docs/ada.md");
      File : Ada.Text_IO.File_Type;
      Snippet : Unbounded_String;
      Active : Boolean := False;
      Indent, Count : Natural := 0;
      Marker : constant String :=
        "<!-- expected output of ada/examples/example.adb -->" & LF
        & "```text" & LF;
      Start : constant Natural := Index (Doc, Marker);
      Args : GNAT.OS_Lib.Argument_List (1 .. 0);
      Status : aliased Integer := -1;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "examples/example.adb");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Clean : constant String := Trim (Line, Ada.Strings.Both);
         begin
            if Clean = "--  docs:start" then
               Assert (not Active, "nested example marker");
               Active := True;
               Indent := Index (Line, "--") - 1;
               Snippet := Null_Unbounded_String;
            elsif Clean = "--  docs:end" then
               Assert (Active, "unmatched example marker");
               Assert
                 (Index (Doc, "```ada" & LF & To_String (Snippet)
                         & "```" & LF) > 0,
                  "Ada block differs from example part"
                  & Natural'Image (Count + 1));
               Active := False;
               Count := Count + 1;
            elsif Active then
               if Line'Length > Indent then
                  Append (Snippet, Line (Indent + 1 .. Line'Last));
               end if;
               Append (Snippet, LF);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (not Active and then Count = 2, "two closed example parts");
      Assert (Start > 0, "missing expected output marker and text block");
      declare
         First : constant Positive := Start + Marker'Length;
         Last : constant Natural := Index (Doc, "```", First);
         Output : constant String := GNAT.Expect.Get_Command_Output
           ("../target/ada/tests/example", Args, "", Status'Access,
            Err_To_Out => True) & LF;
         --  Get_Command_Output removes the final line terminator.
         Pos : Positive := Output'First;
         Line_No : Positive := 1;
         Want_Pos : Positive := First;
      begin
         Assert (Last > First, "missing output block end");
         Assert (Status = 0, "example exit status" & Integer'Image (Status));
         while Want_Pos < Last loop
            declare
               Want_End : constant Natural := Index (Doc, "" & LF, Want_Pos);
               Got_End : constant Natural := Index (Output, "" & LF, Pos);
            begin
               Assert (Want_End > 0 and then Want_End < Last,
                       "unterminated expected output line");
               Assert (Got_End > 0, "missing output line"
                       & Positive'Image (Line_No));
               Assert
                 (Doc (Want_Pos .. Want_End) = Output (Pos .. Got_End),
                  "output line" & Positive'Image (Line_No)
                  & ": expected " & Doc (Want_Pos .. Want_End - 1)
                  & "; got " & Output (Pos .. Got_End - 1));
               Want_Pos := Want_End + 1;
               Pos := Got_End + 1;
               Line_No := Line_No + 1;
            end;
         end loop;
         Assert (Pos = Output'Last + 1,
                 "extra output at line" & Positive'Image (Line_No));
      end;
   end Docs_Hold_The_Example;

   procedure Docs_Name_Every_Function
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Docs_Name_Every_Function
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Doc : constant String := Read_Text ("../docs/ada.md");
      type Sections is array (Positive range <>) of Unbounded_String;
      procedure Names (S : String);
      procedure Names (S : String) is
      begin
         Assert (Index (Doc, "`" & S & "`") > 0, "document names " & S);
      end Names;
   begin
      Names ("Bisect"); Names ("Brent"); Names ("TOMS748");
      Names ("Chandrupatla"); Names ("ITP"); Names ("Ridders");
      Names ("Newton"); Names ("Halley"); Names ("Expand_Bracket");
      Names ("Long_Float_Roots"); Names ("Float_Roots");
      Names ("Ricemath_Roots"); Names ("-gnatVF");
      for Section of Sections'[To_Unbounded_String ("Install"),
                      To_Unbounded_String ("Quick start"),
                      To_Unbounded_String ("Functions"),
                      To_Unbounded_String ("Errors"),
                      To_Unbounded_String ("Number types"),
                      To_Unbounded_String ("Accuracy"),
                      To_Unbounded_String ("Release notes"),
                      To_Unbounded_String ("Help"),
                      To_Unbounded_String ("Technical notes")]
      loop
         Assert (Index (Doc, "## " & To_String (Section) & LF) > 0,
                 "missing section " & To_String (Section));
      end loop;
      Assert (Index (Doc, "TODO") = 0, "unfinished document");
   end Docs_Name_Every_Function;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada documentation");
   end Name;
   function Read_Text (Path : String) return String is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Assert (Ada.Directories.Exists (Path), "missing " & Path);
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & LF);
      end loop;
      Ada.Text_IO.Close (File);
      return To_String (Text);
   end Read_Text;

   overriding procedure Register_Tests (T : in out Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Docs_Hold_The_Example'Access, "Docs_Hold_The_Example");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Docs_Name_Every_Function'Access, "Docs_Name_Every_Function");
   end Register_Tests;
end Test_Docs;
