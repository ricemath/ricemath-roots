with Ada.Containers;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Interfaces;
with Ricemath_Roots.Float_Roots;
with Ricemath_Roots.Generic_Roots;
with Ricemath_Roots.Generic_Roots.Images;
with Ricemath_Roots.Long_Float_Roots;
package body Test_Errors with SPARK_Mode => Off is
   --  Tests exercise non-finite arithmetic and AUnit I/O.
   use Ricemath_Roots;
   use type Ada.Containers.Count_Type;
   function As_Float is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_32, Float);
   generic
      type Real is digits <>;
      with package Roots is new Generic_Roots (Real);
      Big_Exp : Integer;
   procedure Check;
   procedure Check is
      use Roots;
      package Img is new Roots.Images;
      NaN : constant Real := Real (As_Float (16#7FC0_0000#));
      Inf : constant Real := Real (As_Float (16#7F80_0000#));
      Z   : Real := 0.0;
      Info : Error_Info;
      function Best_Of (R : Root_Outcome) return Real is (R.Error.Best);
      Big : constant Real :=
        Real'Value ("1.0e" & Ada.Strings.Fixed.Trim
          (Integer'Image (Big_Exp), Ada.Strings.Both));
   begin
      --  Expected texts: one run of the Rust Display of Error<f64>.
      Info := (No_Sign_Change, -1.0, 1.0, 2.0, 3.0);
      Assert (Img.Image (Info) =
              "no sign change in the bracket [-1, 1]: f(lo) = 2, f(hi) = 3",
              "no sign change");
      Info := (Non_Finite_Value, 0.5, NaN);
      Assert (Img.Image (Info) = "the function returned NaN at x = 0.5",
              "non finite");
      Info := (Invalid_Input, Bad_Bracket);
      Assert (Img.Image (Info) =
              "invalid input: the bracket ends must be finite", "invalid");
      Info := (Iteration_Limit, 0.3, 0.25, 0.5, 1, 3);
      Assert (Img.Image (Info) = "iteration limit reached after 1 iterations:"
              & " best estimate 0.3 in [0.25, 0.5]", "limit");
      Assert (Img.Rust_Image (1.0) = "1" and then Img.Rust_Image (0.1) = "0.1"
              and then Img.Rust_Image (-0.0) = "-0"
              and then Img.Rust_Image (0.0) = "0"
              and then Img.Rust_Image (Inf) = "inf"
              and then Img.Rust_Image (-Inf) = "-inf"
              and then Img.Rust_Image (Z - Z + NaN) = "NaN"
              and then Img.Rust_Image (-2.5) = "-2.5"
              and then Img.Rust_Image (1024.0) = "1024",
              "simple images");
      Assert (Img.Rust_Image (Big) = "1" & [1 .. Big_Exp => '0'], "big");
      Z := Real'Succ (0.0);
      Assert (Real'Value (Img.Rust_Image (Z)) = Z, "smallest subnormal");
      for I in 0 .. 999 loop
         declare
            Span : constant Integer := Real'Machine_Emax - Real'Machine_Emin;
            E    : constant Integer :=
              Real'Machine_Emin + I * (Span - 2) / 999;
            X    : constant Real :=
              Real'Scaling (1.0 + Real (I) / 1000.0, E);
         begin
            Assert (Real'Value (Img.Rust_Image (X)) = X, "read back");
            Assert (Real'Value (Img.Rust_Image (-X)) = -X, "read back neg");
         end;
      end loop;
      declare
         R : constant Root_Outcome :=
           (Status => Ok, Root => (1.0, 1.0, 1.0, 1.0, 0, 0, Exact_Zero));
         Seen : Boolean := False;
      begin
         begin
            Z := Best_Of (R);
         exception
            when Constraint_Error => Seen := True;
         end;
         Assert (Seen, "wrong variant read raises");
      end;
   end Check;
   procedure Check_Float is new Check (Float, Float_Roots, 30);
   procedure Check_Long is new Check (Long_Float, Long_Float_Roots, 300);
   procedure Check_Images (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Images (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Float;
      Check_Long;
   end Check_Images;
   procedure Check_Reader (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Reader (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixtures.Row_Vectors;
      P64 : constant String := "../tests/fixtures/problems.tsv";
      P32 : constant String := "../tests/fixtures/problems_f32.tsv";
      Tab : constant Fixtures.Table := Fixtures.Read (P64);
      R64 : constant Fixtures.Row_Vector := Fixtures.Rows (P64);
      R32 : constant Fixtures.Row_Vector := Fixtures.Rows (P32);
      Present : Boolean;
      V : Long_Float;
      File : Ada.Text_IO.File_Type;
      Seen : Boolean := False;
      Count : Natural := 0;
   begin
      Assert (Tab.Rows.Length = 204 and then Tab.Names.Length = 11,
              "204 rows of 11 columns");
      Assert (Fixtures.Read (P32).Rows.Length = 193, "193 rows");
      Assert (R64.Length = 204 and then R32.Length = 193, "Rows counts");
      Assert (Fixtures.Column (Tab, "halfwidth") = 10
              and then Fixtures.Column (Tab, "zz") = -1, "columns");
      Assert (Fixtures.Text.To_String (R64 (1).Id) = "original.01.00"
              and then Fixtures.Text.To_String (R64 (1).Family) = "f1"
              and then R64 (1).Root = 1.0, "row 1");
      V := Fixtures.Value ("-", Present);
      Assert (not Present and then V = 0.0, "dash");
      V := Fixtures.Value ("-inf", Present);
      Assert (Present and then V < 0.0 and then V < Long_Float'First, "-inf");
      V := Fixtures.Value ("nan", Present);
      Assert (Present and then not (V = V), "nan");
      V := Fixtures.Value ("inf", Present);
      Assert (Present and then V > Long_Float'Last, "inf");
      Ada.Text_IO.Create
        (File, Ada.Text_IO.Out_File, "../target/ada/short_row.tsv");
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      begin
         Count := Natural
           (Fixtures.Read ("../target/ada/short_row.tsv").Rows.Length);
      exception
         when E : Fixtures.Fixture_Error =>
            Seen := Ada.Exceptions.Exception_Message (E) =
              "line 4: bad field count";
      end;
      Assert (Seen and then Count = 0, "short row names line 4");
   end Check_Reader;
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("error texts and fixture reader");
   end Name;
   overriding procedure Register_Tests (T : in out Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Check_Images'Access, "error images and Rust numbers");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Check_Reader'Access, "fixture reader");
   end Register_Tests;
end Test_Errors;
