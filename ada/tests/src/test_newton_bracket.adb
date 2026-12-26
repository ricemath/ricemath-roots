with Ada.Text_IO, Ada.Strings.Fixed, Ada.Strings.Maps, Ada.Unchecked_Conversion;
with Ada.Directories;
with AUnit.Assertions; use AUnit.Assertions;
with Catalog, Generic_Replay, Interfaces; use Interfaces;
with Ricemath_Roots.Generic_Roots; use Ricemath_Roots;
package body Test_Newton_Bracket with SPARK_Mode => Off is
   --  Stateful callbacks and test I/O.
   subtype Wide is Long_Float;
   type Wide_Array is array (Positive range <>) of Wide;
   generic
      type Real is digits <>; Path : String; Want : Positive;
   procedure Check (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package R is new Generic_Roots (Real);
      package G is new Generic_Replay (Real, R, "../tests/fixtures/" & Path);
      Mode : Natural := 0; Base : Long_Long_Integer := 0;
      Report : G.Report;
      procedure Solver (C : G.Case_Data; P : in out G.Probe; O : R.Options;
         Res : out R.Root_Outcome; Run : out Boolean) is
         function F (X : Real) return Real is (G.F (P, X));
         procedure D1 (X : Real; V, D : out Real) is
         begin G.D1 (P, X, V, D); end D1;
         procedure D2 (X : Real; V, D, DD : out Real) is
         begin G.D2 (P, X, V, D, DD); end D2;
         function N is new R.Newton (D1); function H is new R.Halley (D2);
         function B is new R.Bisect (F); function E is new R.Expand_Bracket (F);
         Has : Boolean; Dummy : Wide; pragma Unreferenced (Dummy);
         Root, Left, Right, D, Centre, A, Z, Fa, Fb : Real; S : R.Bracket_Info;
      begin
         if Mode < 3 then
            Dummy := Catalog.D1 (C.P, Wide (C.A), Has);
            Run := Has and then C.Row.Has_X0;
            if not Run then return; end if;
            Res := (case Mode is
               when 0 => B (C.A, C.B, O), when 1 => N (C.A, C.B, C.X0, O),
               when others => H (C.A, C.B, C.X0, O));
         else
            Root := Real (C.Row.Root); Left := Root - C.A; Right := C.B - Root;
            D := Real'Min (Left, Right); Run := D > 0.0 and then D <= Real'Last;
            if not Run then return; end if;
            Centre := Root + (if Left < Right then D / 4.0 else -D / 4.0);
            A := Centre - D / 64.0; Z := Centre + D / 64.0;
            Fa := Real (Catalog.F (C.P, Wide (A)));
            Fb := Real (Catalog.F (C.P, Wide (Z)));
            Run := A /= Z and then Fa /= 0.0 and then Fb /= 0.0
               and then (Fa < 0.0) = (Fb < 0.0)
               and then not (Wide (A) <= C.Row.Root
                             and then C.Row.Root <= Wide (Z));
            if not Run then return; end if;
            S := E (A, Z, 2.0, 60).Bracket;
            Assert (S.Evaluations = P.Calls and then P.Calls <= 122
               and then S.Lo >= C.A and then S.Hi <= C.B
               and then Wide (S.Lo) <= C.Row.Root
               and then C.Row.Root <= Wide (S.Hi), "P O");
            Res := B (S.Lo, S.Hi, O);
            if Res.Status = Ok then
               Res.Root.Evaluations := Res.Root.Evaluations + S.Evaluations;
            end if;
         end if;
      end Solver;
      function Bound (C : G.Case_Data) return G.Counter is
        (if Mode = 0 then G.Bisection_Bound (C)
         elsif Mode = 3 then 122 + G.Bisection_Bound (C)
         else 2 * G.Bisection_Bound (C) + 1);
      procedure Replay is new G.Replay (Solver, Bound);
   begin
      Replay (Report); Base := Report.Evaluations;
      for M in 1 .. 3 loop
         Mode := M; Replay (Report);
         Assert (Report.Rows = Want and then (M = 3
            or else Report.Evaluations < Base), "totals");
      end loop;
   end Check;
   procedure Check_Long is new Check (Wide, "problems.tsv", 157);
   procedure Check_Float is new Check (Float, "problems_f32.tsv", 147);
   procedure Every_Rust_Function_Has_An_Ada_Subprogram
      (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T); use Ada.Text_IO, Ada.Strings.Fixed;
      package R is new Generic_Roots (Wide);
      function From_Bits is new
         Ada.Unchecked_Conversion (Unsigned_32, IEEE_Float_32);
      NaN : constant Wide := Wide (From_Bits (16#7FC0_0000#));
      Inf : constant Wide := Wide (From_Bits (16#7F80_0000#));
      Bad : Wide := 0.0; Mode : Natural := 0; Calls : Unsigned_32 := 0;
      Points : array (1 .. 1000) of Wide;
      V : R.Root_Outcome; Vb, Vb2 : R.Bracket_Outcome; Halley : Boolean := False;
      function F (X : Wide) return Wide is
      begin
         Calls := Calls + 1; Points (Integer (Calls)) := X;
         return (case Mode is
            when 1 => X * X + 1.0, when 2 => Bad,
            when 3 => (if X = 0.5 then Bad else X), when 4 => X - 0.9,
            when 5 => X - 1.0, when 6 => X - 3.5, when 7 => 1.0,
            when others => X * X - 2.0);
      end F;
      procedure First (X : Wide; Y, D : out Wide) is
      begin Y := F (X);
         D := (if Mode = 4 then -100.0 * Y elsif Mode = 5 then 1.0 else 2.0 * X);
      end First;
      procedure Second (X : Wide; Y, D, DD : out Wide) is
      begin First (X, Y, D);
         DD := (if Mode = 4 then 0.0 elsif Mode = 5 then Bad else 2.0);
      end Second;
      function N is new R.Newton (First); function H is new R.Halley (Second);
      function E is new R.Expand_Bracket (F); use type R.Bracket_Info;
      function Bisect is new R.Bisect (F); function Brent is new R.Brent (F);
      function Chandrupatla is new R.Chandrupatla (F);
      function Itp is new R.ITP (F); function Ridders is new R.Ridders (F);
      function Toms748 is new R.TOMS748 (F);
      pragma Unreferenced (Bisect, Brent, Chandrupatla, Itp, Ridders, Toms748);
      procedure Solve (A, B, X : Wide; O : R.Options := R.Default_Options) is
      begin Calls := 0;
         V := (if Halley then H (A, B, X, O) else N (A, B, X, O));
      end Solve;
      Names : constant String := "|bisect|brent|chandrupatla|itp|ridders|"
         & "toms748|newton|halley|expand_bracket|";
      File : File_Type; Count : Natural := 0;
      Tokens : constant Ada.Strings.Maps.Character_Set :=
         Ada.Strings.Maps.To_Set ("abcdefghijklmnopqrstuvwxyz0123456789_");
      Seen : array (Names'Range) of Boolean := [others => False];
      --  A root export that a spec marks `kind: helper` is not a solver and
      --  has no Ada port (tests/validation_pages.rs skips it the same way).
      function Is_Helper (Name : String) return Boolean is
         use Ada.Directories;
         Search : Search_Type; Item : Directory_Entry_Type;
         Spec : File_Type; Helper, Exports, Found : Boolean := False;
      begin
         Start_Search (Search, "../spec", "*.yaml",
            [Ordinary_File => True, others => False]);
         while not Found and then More_Entries (Search) loop
            Get_Next_Entry (Search, Item);
            Open (Spec, In_File, Full_Name (Item));
            Helper := False; Exports := False;
            while not End_Of_File (Spec) loop
               declare
                  L : constant String :=
                     Trim (Get_Line (Spec), Ada.Strings.Both);
               begin
                  Helper := Helper or else L = "kind: helper";
                  Exports := Exports or else L = "export: " & Name;
               end;
            end loop;
            Close (Spec); Found := Helper and then Exports;
         end loop;
         End_Search (Search);
         return Found;
      end Is_Helper;
      procedure Test_Errors is
      begin
         for Kind in Boolean loop
            Halley := Kind; Mode := 1; Solve (-1.0, 1.0, 0.0);
            Assert (V.Status = No_Sign_Change, "sign error");
            for Invalid of Wide_Array'(NaN, Inf) loop
               Bad := Invalid; Mode := 2; Solve (-1.0, 1.0, 0.0);
               Assert (V.Status = Non_Finite_Value, "value");
            end loop;
            Mode := 0;
            for I in 1 .. 7 loop
               Solve ((if I = 1 then NaN elsif I = 2 then Inf else 0.0),
                  2.0, (case I is when 3 => NaN, when 4 => Inf,
                     when 5 => -1.0, when 6 => 3.0, when others => 1.0),
                  (if I = 7 then (-1.0, 0.0, 100) else R.Default_Options));
               Assert (V.Status = Invalid_Input and then Calls = 0, "input");
            end loop;
            Solve (0.0, 2.0, 1.0, (0.0, 0.0, 1));
            Assert (V.Status = Iteration_Limit and then V.Error.Iterations = 1
               and then V.Error.Evaluations = 3, "limit");
            Mode := 3; Solve (-1.0, 1.0, 0.5);
            Assert (V.Status = Non_Finite_Value and then V.Error.X = 0.5, "in");
            Mode := 4; Solve (0.0, 1.0, 0.1, (0.0, 0.0, 3));
            Assert (V.Status = Iteration_Limit and then Calls = 5
               and then abs (Points (4) - 0.11) < 2.0**(-52)
               and then Points (5) = (Points (4) + 1.0) / 2.0, "bisects");
         end loop;
         Mode := 5;
         for D of Wide_Array'(NaN, Inf) loop
            Bad := D; Solve (0.0, 3.0, 0.0);
            Assert (V.Status = Ok and then abs (V.Root.Root - 1.0) < 1.0e-11
               and then Points (4) = 1.5, "Halley rejects correction");
         end loop;
         --  |adj| = 1 here: Halley takes the Newton step, x = 1.
         Bad := -2.0; Solve (0.0, 3.0, 0.0);
         Assert (V.Status = Ok and then abs (V.Root.Root - 1.0) < 1.0e-11
            and then Points (4) = 1.0, "Halley takes the Newton step");
      end Test_Errors;
   begin
      Test_Errors; Mode := 6; Calls := 0; Vb := E (2.0, 0.0, 2.0, 2);
      Assert (Vb.Status = Ok and then Vb.Bracket = (-3.0, 5.0, -6.5, 1.5, 6)
         and then Points (1 .. 6) = [0.0, 2.0, -1.0, 3.0, -3.0, 5.0], "fixed");
      Mode := 7;
      for Steps in 0 .. 2 loop
         Calls := 0; Vb := E (0.0, 2.0, 2.0, Unsigned_32 (Steps));
         Assert (Vb.Status = No_Sign_Change and then Vb.Error.F_Lo = 1.0
            and then Vb.Error.Lo = 1.0 - 2.0**Steps and then Vb.Error.F_Hi = 1.0
            and then Vb.Error.Hi = 1.0 + 2.0**Steps
            and then Calls = Unsigned_32 (2 + 2 * Steps), "last interval");
      end loop;
      Vb := E (-Wide'Last, Wide'Last, 2.0, 1);
      Assert (Vb.Status = Invalid_Input and then Vb.Error.Reason = Bad_Expansion,
         "overflow");
      for Fc of Wide_Array'(0.0, 1.0, -2.0, NaN, Inf) loop
         Calls := 0; Vb := E (0.0, 1.0, Fc, 2);
         Assert (Vb.Error.Reason = Bad_Factor and then Calls = 0, "factor");
      end loop;
      Vb := E (NaN, 1.0, 2.0, 2); Vb2 := E (-Inf, 1.0, 2.0, 2);
      Assert (Vb.Status = Invalid_Input and then Vb2.Status = Invalid_Input
         and then Calls = 0, "end");
      Open (File, In_File, "../src/lib.rs");
      while not End_Of_File (File) loop
         declare
            Line : constant String := Get_Line (File);
            Start : Natural := Index (Line, "::") + 2; Stop, Pos : Natural;
         begin
            while Index (Line, "pub use ") = 1 and then Start <= Line'Last
               and then Index (Line, "float::") + Index (Line, "options::")
                  + Index (Line, "outcome::") = 0
            loop
               Find_Token (Line, Tokens, Start, Ada.Strings.Inside, Pos, Stop);
               exit when Pos = 0;
               declare
                  Name : constant String := Line (Pos .. Stop);
                  Key : constant Natural := Index (Names, "|" & Name & "|");
               begin
                  if not Is_Helper (Name) then
                     Assert (Key > 0, "missing Ada port: " & Name);
                     Assert (not Seen (Key), "duplicate");
                     Seen (Key) := True; Count := Count + 1;
                  end if;
                  Start := Stop + 1;
               end;
            end loop;
         end;
      end loop;
      Close (File); Assert (Count = 9, "Rust/Ada solver set");
   end Every_Rust_Function_Has_An_Ada_Subprogram;
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin return AUnit.Format ("Newton Halley and expansion"); end Name;
   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Every_Rust_Function_Has_An_Ada_Subprogram'Access,
         "every Rust function has an Ada subprogram");
      Register_Routine (T, Check_Long'Access, "Long_Float routes");
      Register_Routine (T, Check_Float'Access, "Float routes");
   end Register_Tests;
end Test_Newton_Bracket;
