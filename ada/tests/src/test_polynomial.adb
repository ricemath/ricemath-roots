with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Interfaces;
with Ricemath_Roots.Float_Polynomial;
with Ricemath_Roots.Long_Float_Polynomial;
with Ricemath_Roots.Long_Float_Roots;
package body Test_Polynomial with SPARK_Mode => Off is
   --  Tests read the fixture file of the Rust test and use non-finite input.
   use Ricemath_Roots;
   use type Interfaces.Unsigned_32;
   package P renames Long_Float_Polynomial;
   package Math renames Ada.Numerics.Long_Elementary_Functions;
   Path : constant String :=
     "../tests/fixtures_polynomial/polynomial_roots.tsv";
   Epsilon : constant Long_Float := 2.0 ** (-52);
   package Line_Vectors is new Ada.Containers.Vectors
     (Positive, Ada.Strings.Unbounded.Unbounded_String,
      Ada.Strings.Unbounded."=");
   --  Line 1 holds the column names; the other lines are the rows.
   type Table is record
      Lines : Line_Vectors.Vector;
   end record;
   function Read (File_Name : String) return Table;
   type Numbers is array (Positive range <>) of Long_Float;
   --  Split a field at a separator and read each part as a number.
   function Parse (Field : String; Sep : Character) return Numbers;
   function Field (T : Table; Row : Positive; Name : String)
      return String;
   function Hypot (X, Y : Long_Float) return Long_Float;
   function Column (T : Table; Name : String) return Natural;
   function Tab_Field (Line : String; Index : Natural) return String;
   --  Solve one fixture row; compare with the oracle roots.
   procedure Check_Row
     (T : Table; Row : Positive; Quick : Boolean; Max_Iter : Natural);
   procedure Check_Errors (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Roots : constant P.Complex_Array (0 .. 1) :=
        [(1.0, 0.0), (2.0 + 1.0e-9, 0.0)];
      Errs  : P.Real_Array (0 .. 1);
      R     : P.Outcome;
   begin
      P.Polynomial_Root_Errors ([2.0, -3.0, 1.0], Roots, Errs, R);
      Assert (R.Status = Ok and then Errs (0) = 0.0
              and then Errs (1) > 1.0e-9 and then Errs (1) < 3.0e-9,
              "error bounds");
   end Check_Errors;
   procedure Check_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Zero  : Long_Float := 0.0;
      Nan   : Long_Float;
      Roots : P.Complex_Array (0 .. 1) := [others => (0.0, 0.0)];
      Work  : P.Real_Array (0 .. 8) := [others => 0.0];
      Errs  : P.Real_Array (0 .. 0);
      R     : P.Outcome;
      None  : P.Options := Long_Float_Roots.Default_Options;
      function Bad (X : P.Outcome) return Boolean
      is (X.Status = Invalid_Input);
   begin
      Zero := Zero / Zero;
      Nan := Zero;
      Assert (Bad (P.Quadratic_Roots (0.0, 1.0, 1.0)), "a = 0");
      Assert (Bad (P.Quadratic_Roots (1.0, Nan, 1.0)), "NaN");
      Assert (Bad (P.Cubic_Roots (0.0, 1.0, 1.0, 1.0)), "cubic a = 0");
      P.Polynomial_Roots ([1.0], Roots, Work, Result => R);
      Assert (Bad (R), "one coefficient");
      P.Polynomial_Roots ([1.0, 0.0, 0.0], Roots, Work, Result => R);
      Assert (Bad (R), "zero leading");
      P.Polynomial_Roots ([1.0, Nan, 1.0], Roots, Work, Result => R);
      Assert (Bad (R), "NaN coefficient");
      P.Polynomial_Roots ([1.0, 1.0, 1.0], Roots (0 .. 0), Work, Result => R);
      Assert (Bad (R), "short roots");
      P.Polynomial_Roots ([1.0, 1.0, 1.0], Roots, Work (0 .. 7), Result => R);
      Assert (Bad (R), "short work");
      None.Max_Iter := 0;
      P.Polynomial_Roots ([1.0, 1.0, 1.0], Roots, Work, None, R);
      Assert (Bad (R), "max_iter 0");
      P.Polynomial_Root_Errors ([1.0, 1.0, 1.0], Roots, Errs, R);
      Assert (Bad (R), "short errors");
      None.Max_Iter := 1;
      declare
         Wilk : P.Real_Array (0 .. 20);
         Rts  : P.Complex_Array (0 .. 19) := [others => (0.0, 0.0)];
         Wk   : P.Real_Array (0 .. P.Polynomial_Roots_Work_Len (20) - 1) :=
           [others => 0.0];
      begin
         --  x^20 - x^19 - ... uses a dense polynomial that needs sweeps.
         for I in Wilk'Range loop
            Wilk (I) :=
              Long_Float (I + 1) * (if I mod 2 = 0 then 1.0 else -1.0);
         end loop;
         P.Polynomial_Roots (Wilk, Rts, Wk, None, R);
         Assert (R.Status = Iteration_Limit and then R.Error.Iterations = 1,
                 "iteration limit");
      end;
   end Check_Invalid;
   procedure Check_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Fixture : constant Table := Read (Path);
   begin
      Assert (Natural (Fixture.Lines.Length) > 11, "fixture rows");
      for Row in 1 .. Natural (Fixture.Lines.Length) - 1 loop
         Check_Row (Fixture, Row, False, 100);
      end loop;
   end Check_Replay;
   procedure Check_Row
     (T : Table; Row : Positive; Quick : Boolean; Max_Iter : Natural)
   is
      pragma Unreferenced (Quick, Max_Iter);
      Id    : constant String := Field (T, Row, "id");
      C     : constant Numbers := Parse (Field (T, Row, "coefficients"), ',');
      Kappa : constant Numbers := Parse (Field (T, Row, "kappa"), ';');
      Mult  : constant Numbers := Parse (Field (T, Row, "mult"), ';');
      Pairs : constant String := Field (T, Row, "roots");
      N     : constant Natural := C'Length - 1;
      Coef  : P.Real_Array (0 .. N);
      Roots : P.Complex_Array (0 .. N - 1) := [others => (0.0, 0.0)];
      Work  : P.Real_Array (0 .. P.Polynomial_Roots_Work_Len (N) - 1) :=
        [others => 0.0];
      Result : P.Outcome;
      Used  : array (0 .. N - 1) of Boolean := [others => False];
      Want_Re, Want_Im : Numbers (1 .. N);
      First : Positive := Pairs'First;
      Next  : Natural;
      Colon : Natural;
   begin
      for I in Coef'Range loop
         Coef (I) := C (I + 1);
      end loop;
      for K in 1 .. N loop
         Next := Ada.Strings.Fixed.Index (Pairs, ";", First);
         if Next = 0 then
            Next := Pairs'Last + 1;
         end if;
         Colon := Ada.Strings.Fixed.Index (Pairs (First .. Next - 1), ":");
         Want_Re (K) := Long_Float'Value (Pairs (First .. Colon - 1));
         Want_Im (K) := Long_Float'Value (Pairs (Colon + 1 .. Next - 1));
         First := Next + 1;
      end loop;
      P.Polynomial_Roots (Coef, Roots, Work, Result => Result);
      Assert (Result.Status = Ok, Id & ": roots");
      for K in 1 .. N loop
         declare
            Best : Integer := -1;
            Dist : Long_Float := Long_Float'Last;
            D    : Long_Float;
            Size : constant Long_Float := Hypot (Want_Re (K), Want_Im (K));
            Tol  : constant Long_Float :=
              16.0 * Math."**" (4.0 * Long_Float (N) * Epsilon * Kappa (K),
                                1.0 / Mult (K)) + 4.0 * Epsilon * Size;
         begin
            for J in Roots'Range loop
               D := Hypot (Roots (J).Re - Want_Re (K),
                           Roots (J).Im - Want_Im (K));
               if not Used (J) and then D < Dist then
                  Best := J;
                  Dist := D;
               end if;
            end loop;
            Used (Best) := True;
            Assert (Dist <= Tol, Id & ": root distance");
         end;
      end loop;
      for Z of Roots loop
         if Z.Im > 0.0 then
            declare
               Found : Boolean := False;
            begin
               for W of Roots loop
                  Found := Found or else (W.Re = Z.Re and then W.Im = -Z.Im);
               end loop;
               Assert (Found, Id & ": exact conjugate");
            end;
         end if;
      end loop;
   end Check_Row;
   procedure Check_Small (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Small (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Q  : constant P.Outcome := P.Quadratic_Roots (1.0, -3.0, 2.0);
      Cb : constant P.Outcome := P.Cubic_Roots (1.0, -6.0, 11.0, -6.0);
      Cx : constant P.Outcome := P.Cubic_Roots (1.0, 0.0, 1.0, 0.0);
      Fq : constant Float_Polynomial.Outcome :=
        Float_Polynomial.Quadratic_Roots (1.0, -3.0, 2.0);
      Big : constant Long_Float := 2.0 ** 1000;
      Small : constant P.Outcome := P.Quadratic_Roots (1.0, 1.0, 1.0);
      Scaled : constant P.Outcome := P.Quadratic_Roots (Big, Big, Big);
      Wide : constant P.Outcome := P.Quadratic_Roots (1.0, 1.0e8, 1.0);
   begin
      Assert (Q.Status = Ok and then Q.Small.Re (0) = 1.0
              and then Q.Small.Re (1) = 2.0 and then Q.Small.Im (0) = 0.0,
              "quadratic 1 and 2");
      Assert (Cb.Status = Ok
              and then (abs (Cb.Small.Re (0) - 1.0) < 1.0e-12
                        or else abs (Cb.Small.Re (0) - 2.0) < 1.0e-12
                        or else abs (Cb.Small.Re (0) - 3.0) < 1.0e-12),
              "cubic real root");
      Assert (Cx.Status = Ok and then Cx.Small.Re (0) = 0.0
              and then abs (Cx.Small.Im (1) - 1.0) < 1.0e-12
              and then Cx.Small.Im (2) = -Cx.Small.Im (1),
              "cubic with a complex pair");
      Assert (Fq.Status = Ok and then Fq.Small.Re (0) = 1.0
              and then Fq.Small.Re (1) = 2.0, "Float quadratic");
      Assert (Small.Status = Ok and then Scaled.Status = Ok
              and then Small.Small.Re (0) = Scaled.Small.Re (0)
              and then Small.Small.Re (1) = Scaled.Small.Re (1)
              and then Small.Small.Im (0) = Scaled.Small.Im (0),
              "no overflow");
      Assert (Wide.Status = Ok and then
              abs (Wide.Small.Re (0) * Wide.Small.Re (1) - 1.0)
                <= 4.0 * Epsilon,
              "no cancellation");
   end Check_Small;
   function Column (T : Table; Name : String) return Natural is
      Header : constant String :=
        Ada.Strings.Unbounded.To_String (T.Lines (1));
   begin
      for I in 0 .. 20 loop
         if Tab_Field (Header, I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;
   --  Given docs/ada.md, Then it holds the example and its output.
   procedure Doc_Example (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Doc_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Real_IO is new Ada.Text_IO.Float_IO (Long_Float);
      C    : constant P.Real_Array := [5.0, 2.0, 1.0];
      Z    : P.Complex_Array (0 .. 1);
      Work : P.Real_Array (0 .. P.Polynomial_Roots_Work_Len (2) - 1);
      R    : P.Outcome;
      File : Ada.Text_IO.File_Type;
      Code, First, Second : Boolean := False;
      Line_Re, Line_Im : String (1 .. 12);
   begin
      P.Polynomial_Roots (C, Z, Work, Result => R);
      Assert (R.Status = Ok, "example runs");
      Real_IO.Put (Line_Re, Z (0).Re, Aft => 6, Exp => 0);
      Real_IO.Put (Line_Im, Z (0).Im, Aft => 6, Exp => 0);
      Assert (Ada.Strings.Fixed.Trim (Line_Re, Ada.Strings.Both) & " "
              & Ada.Strings.Fixed.Trim (Line_Im, Ada.Strings.Both)
              = "-1.000000 2.000000", "first root prints as the document");
      Real_IO.Put (Line_Im, Z (1).Im, Aft => 6, Exp => 0);
      Assert (Ada.Strings.Fixed.Trim (Line_Im, Ada.Strings.Both)
              = "-2.000000", "second root prints as the document");
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../docs/ada.md");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Code := Code or else
              Line = "P.Polynomial_Roots (C, Z, Work, Result => R);";
            First := First or else Line = "-1.000000 2.000000";
            Second := Second or else Line = "-1.000000 -2.000000";
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Code and then First and then Second,
              "docs/ada.md holds the example");
   end Doc_Example;
   function Field (T : Table; Row : Positive; Name : String)
      return String
   is (Tab_Field (Ada.Strings.Unbounded.To_String (T.Lines (Row + 1)),
                  Column (T, Name)));
   function Hypot (X, Y : Long_Float) return Long_Float
   is (Math.Sqrt (X * X + Y * Y));
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("polynomial roots");
   end Name;
   function Parse (Field : String; Sep : Character) return Numbers is
      Count : constant Natural :=
        1 + Ada.Strings.Fixed.Count (Field, String'(1 => Sep));
      Result : Numbers (1 .. Count);
      First  : Positive := Field'First;
      Next   : Natural;
   begin
      for I in 1 .. Count loop
         Next := Ada.Strings.Fixed.Index (Field, String'(1 => Sep), First);
         if Next = 0 then
            Next := Field'Last + 1;
         end if;
         Result (I) := Long_Float'Value (Field (First .. Next - 1));
         First := Next + 1;
      end loop;
      return Result;
   end Parse;
   function Read (File_Name : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, File_Name);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Result.Lines.Append
                 (Ada.Strings.Unbounded.To_Unbounded_String (Line));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;
   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Replay'Access, "fixture replay");
      Register_Routine (T, Check_Small'Access, "quadratic and cubic");
      Register_Routine (T, Check_Invalid'Access, "invalid input and limit");
      Register_Routine (T, Check_Errors'Access, "root error bounds");
      Register_Routine
        (T, Doc_Example'Access, "polynomial example in docs/ada.md");
   end Register_Tests;
   function Tab_Field (Line : String; Index : Natural) return String is
      First : Positive := Line'First;
      Last  : Natural;
   begin
      for I in 1 .. Index loop
         First :=
           Ada.Strings.Fixed.Index (Line, String'(1 => ASCII.HT), First) + 1;
      end loop;
      Last := Ada.Strings.Fixed.Index (Line, String'(1 => ASCII.HT), First);
      return Line (First .. (if Last = 0 then Line'Last else Last - 1));
   end Tab_Field;
end Test_Polynomial;
