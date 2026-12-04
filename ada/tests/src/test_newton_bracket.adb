with Ada.Text_IO, Ada.Strings.Fixed, Ada.Unchecked_Conversion;
with AUnit.Assertions; use AUnit.Assertions;
with Catalog, Generic_Replay, Interfaces;
use Interfaces;
with Ricemath_Roots.Generic_Roots;
use Ricemath_Roots;

package body Test_Newton_Bracket
  with SPARK_Mode => Off
is
   --  Stateful callbacks and test I/O.
   subtype Wide is Long_Float;
   generic
      type Real is digits <>;
      Path : String;
      Want : Positive;
   procedure Check (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package R is new Generic_Roots (Real);
      package G is new Generic_Replay (Real, R, "../tests/fixtures/" & Path);
      Mode                : Natural := 0;
      Baseline, Expansion : Long_Long_Integer := 0;
      Report              : G.Report;
      procedure Solver
        (C      : G.Case_Data;
         P      : in out G.Probe;
         O      : R.Options;
         Result : out R.Root_Outcome;
         Run    : out Boolean);
      procedure Solver
        (C      : G.Case_Data;
         P      : in out G.Probe;
         O      : R.Options;
         Result : out R.Root_Outcome;
         Run    : out Boolean)
      is
         function F (X : Real) return Real
         is (G.F (P, X));
         procedure D1 (X : Real; V, D : out Real);
         procedure D1 (X : Real; V, D : out Real) is
         begin
            G.D1 (P, X, V, D);
         end D1;
         procedure D2 (X : Real; V, D, DD : out Real);
         procedure D2 (X : Real; V, D, DD : out Real) is
         begin
            G.D2 (P, X, V, D, DD);
         end D2;
         function N is new R.Newton (D1);
         function H is new R.Halley (D2);
         function B is new R.Bisect (F);
         function E is new R.Expand_Bracket (F);
         Has                                        : Boolean;
         Dummy                                      : Wide;
         pragma Unreferenced (Dummy);
         Root, Left, Right, D, Centre, A, Z, Fa, Fb : Real;
         Br                                         : R.Bracket_Outcome;
      begin
         Run := True;
         if Mode < 3 then
            Dummy := Catalog.D1 (C.P, Wide (C.A), Has);
            Run := Has and then C.Row.Has_X0;
            if not Run then
               return;
            end if;
            Result :=
              (case Mode is
                 when 0      => B (C.A, C.B, O),
                 when 1      => N (C.A, C.B, C.X0, O),
                 when others => H (C.A, C.B, C.X0, O));
         else
            Root := Real (C.Row.Root);
            Left := Root - C.A;
            Right := C.B - Root;
            D := Real'Min (Left, Right);
            Run := D > 0.0 and then D <= Real'Last;
            if not Run then
               return;
            end if;
            Centre := Root + (if Left < Right then D / 4.0 else -D / 4.0);
            A := Centre - D / 64.0;
            Z := Centre + D / 64.0;
            Fa := Real (Catalog.F (C.P, Wide (A)));
            Fb := Real (Catalog.F (C.P, Wide (Z)));
            Run :=
              A /= Z
              and then Fa /= 0.0
              and then Fb /= 0.0
              and then (Fa < 0.0) = (Fb < 0.0)
              and then not (Wide (A) <= C.Row.Root
                            and then C.Row.Root <= Wide (Z));
            if not Run then
               return;
            end if;
            Br := E (A, Z, 2.0, 60);
            Assert (Br.Status = Ok, "expansion status");
            Assert
              (Br.Bracket.Evaluations = P.Calls
               and then P.Calls <= 122
               and then Br.Bracket.Lo >= C.A
               and then Br.Bracket.Hi <= C.B
               and then Wide (Br.Bracket.Lo) <= C.Row.Root
               and then C.Row.Root <= Wide (Br.Bracket.Hi)
               and then Br.Bracket.F_Lo
                        = Real (Catalog.F (C.P, Wide (Br.Bracket.Lo)))
               and then Br.Bracket.F_Hi
                        = Real (Catalog.F (C.P, Wide (Br.Bracket.Hi))),
               "expansion P O");
            Expansion := Expansion + Long_Long_Integer (P.Calls);
            Result := B (Br.Bracket.Lo, Br.Bracket.Hi, O);
            if Result.Status = Ok then
               Result.Root.Evaluations :=
                 Result.Root.Evaluations + Br.Bracket.Evaluations;
            end if;
         end if;
      end Solver;
      function Bound (C : G.Case_Data) return G.Counter
      is (if Mode = 0
          then G.Bisection_Bound (C)
          elsif Mode = 3
          then 122 + G.Bisection_Bound (C)
          else 2 * G.Bisection_Bound (C) + 1);
      procedure Replay is new G.Replay (Solver, Bound);
   begin
      for M in 0 .. 3 loop
         Mode := M;
         Replay (Report);
         if M = 0 then
            Baseline := Report.Evaluations;
            Assert (Report.Rows = Want, "same-row baseline");
         elsif M < 3 then
            Assert
              (Report.Rows = Want and then Report.Evaluations < Baseline,
               "derivative rows/total");
         else
            Assert (Expansion < Baseline, "expansion total");
         end if;
      end loop;
   end Check;
   procedure Check_Long is new Check (Wide, "problems.tsv", 157);
   procedure Check_Float is new Check (Float, "problems_f32.tsv", 147);
   procedure Edges (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Edges (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package R is new Generic_Roots (Wide);
      function From_Bits is new
        Ada.Unchecked_Conversion (Unsigned_32, IEEE_Float_32);
      Bad    : Wide := 0.0;
      Mode   : Natural := 0;
      Calls  : Unsigned_32 := 0;
      Points : array (1 .. 1000) of Wide;
      V      : R.Root_Outcome;
      Br     : R.Bracket_Outcome;
      function F (X : Wide) return Wide;
      function F (X : Wide) return Wide is
      begin
         Calls := Calls + 1;
         Points (Integer (Calls)) := X;
         return
           (case Mode is
              when 1      => X * X + 1.0,
              when 2      => Bad,
              when 3      => (if X = 0.5 then Bad else X),
              when 4      => X - 0.9,
              when 5      => X - 1.0,
              when 6      => X - 3.5,
              when 7      => 1.0,
              when others => X * X - 2.0);
      end F;
      procedure First (X : Wide; Y, D : out Wide);
      procedure First (X : Wide; Y, D : out Wide) is
      begin
         Y := F (X);
         D := 2.0 * X;
         if Mode = 4 then
            D := -100.0 * Y;
         elsif Mode = 5 then
            D := 1.0;
         end if;
      end First;
      procedure Second (X : Wide; Y, D, DD : out Wide);
      procedure Second (X : Wide; Y, D, DD : out Wide) is
      begin
         First (X, Y, D);
         DD := 2.0;
         if Mode = 4 then
            DD := 0.0;
         elsif Mode = 5 then
            DD := Bad;
         end if;
      end Second;
      function N is new R.Newton (First);
      function H is new R.Halley (Second);
      function E is new R.Expand_Bracket (F);
      use type R.Bracket_Info;
      procedure Test_Derivatives;
      procedure Test_Derivatives is
      begin
         for Halley in Boolean loop
            for M in 0 .. 4 loop
               Mode := M;
               Calls := 0;
               Bad := Wide (From_Bits (16#7FC0_0000#));
               V :=
                 (if Halley
                  then H (0.0, 1.0, 0.1, (0.0, 0.0, 3))
                  else N (0.0, 1.0, 0.1, (0.0, 0.0, 3)));
               if M < 2 then
                  Assert (V.Status = No_Sign_Change, "sign error");
               elsif M = 2 then
                  Assert (V.Status = Non_Finite_Value, "nonfinite value");
               elsif M = 4 then
                  Assert
                    (V.Status = Iteration_Limit
                     and then Calls = 5
                     and then abs (Points (4) - 0.11) < 2.0**(-52)
                     and then Points (5) = (Points (4) + 1.0) / 2.0,
                     "bisects after two steps without halving");
               end if;
            end loop;
            for I in 1 .. 6 loop
               Calls := 0;
               Mode := 0;
               V :=
                 (if Halley
                  then
                    H
                      (0.0,
                       2.0,
                       (if I = 1
                        then -1.0
                        elsif I = 2
                        then 3.0
                        elsif I = 3
                        then Bad
                        else 1.0),
                       (if I = 4 then (-1.0, 0.0, 100) else (0.0, 0.0, 1)))
                  else
                    N
                      (0.0,
                       2.0,
                       (if I = 1
                        then -1.0
                        elsif I = 2
                        then 3.0
                        elsif I = 3
                        then Bad
                        else 1.0),
                       (if I = 4 then (-1.0, 0.0, 100) else (0.0, 0.0, 1))));
               Assert
                 ((if I <= 4
                   then V.Status = Invalid_Input and then Calls = 0
                   else
                     V.Status = Iteration_Limit
                     and then V.Error.Iterations = 1
                     and then V.Error.Evaluations = 3),
                  "invalid start/options or iteration limit");
            end loop;
         end loop;
         Mode := 3;
         V := H (-1.0, 1.0, 0.5);
         Assert
           (V.Status = Non_Finite_Value and then V.Error.X = 0.5,
            "interior nonfinite value");
         for Infinity in Boolean loop
            Bad :=
              Wide
                (From_Bits
                   ((if Infinity then 16#7F80_0000# else 16#7FC0_0000#)));
            Calls := 0;
            Mode := 0;
            V := N (Bad, 2.0, 1.0);
            Assert (V.Status = Invalid_Input and then Calls = 0, "bad end");
            V := H (0.0, 2.0, Bad);
            Assert (V.Status = Invalid_Input and then Calls = 0, "bad start");
            Mode := 2;
            V := H (-1.0, 1.0, 0.0);
            Assert (V.Status = Non_Finite_Value, "bad endpoint value");
         end loop;
         for I in 1 .. 3 loop
            Calls := 0;
            Mode := 5;
            Bad :=
              (if I = 3
               then -2.0
               else
                 Wide
                   (From_Bits
                      ((if I = 1 then 16#7FC0_0000# else 16#7F80_0000#))));
            V := H (0.0, 3.0, 0.0);
            Assert
              (V.Status = Ok
               and then abs (V.Root.Root - 1.0) < 1.0e-11
               and then Points (4) = 1.5,
               "Halley rejects correction");
         end loop;
      end Test_Derivatives;
      procedure Test_Expansion;
      procedure Test_Expansion is
      begin
         Mode := 6;
         Calls := 0;
         Br := E (2.0, 0.0, 2.0, 2);
         Assert
           (Br.Status = Ok
            and then Br.Bracket = (-3.0, 5.0, -6.5, 1.5, 6)
            and then Points (1 .. 6) = [0.0, 2.0, -1.0, 3.0, -3.0, 5.0],
            "fixed centre and reversed ends");
         Mode := 7;
         Br := E (0.0, 2.0, 2.0, 2);
         Assert
           (Br.Status = No_Sign_Change
            and then Br.Error.Lo = -3.0
            and then Br.Error.Hi = 5.0,
            "last interval");
         Br := E (0.0, 2.0, 2.0, 0);
         Assert
           (Br.Status = No_Sign_Change
            and then Br.Error.Lo = 0.0
            and then Br.Error.Hi = 2.0
            and then Br.Error.F_Lo = 1.0
            and then Br.Error.F_Hi = 1.0,
            "zero steps");
         Br := E (-Wide'Last, Wide'Last, 2.0, 1);
         Assert
           (Br.Status = Invalid_Input and then Br.Error.Reason = Bad_Expansion,
            "expansion overflow");
         Bad := Wide (From_Bits (16#7FC0_0000#));
         Calls := 0;
         Br := E (Bad, 1.0, 2.0, 2);
         Assert (Br.Status = Invalid_Input and then Calls = 0, "bad end");
         for I in 1 .. 3 loop
            Calls := 0;
            Br :=
              E
                (0.0,
                 1.0,
                 (if I = 1
                  then 1.0
                  else
                    Wide
                      (From_Bits
                         ((if I = 2 then 16#7FC0_0000# else 16#7F80_0000#)))),
                 2);
            Assert
              (Br.Status = Invalid_Input
               and then Calls = 0
               and then Br.Error.Reason = Bad_Factor,
               "invalid factor");
         end loop;
      end Test_Expansion;
   begin
      Test_Derivatives;
      Test_Expansion;
   end Edges;
   procedure Every_Rust_Function_Has_An_Ada_Subprogram
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Every_Rust_Function_Has_An_Ada_Subprogram
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use Ada.Text_IO, Ada.Strings.Fixed;
      package R is new Generic_Roots (Wide);
      function F (X : Wide) return Wide
      is (X);
      function Bisect is new R.Bisect (F);
      function Brent is new R.Brent (F);
      function Chandrupatla is new R.Chandrupatla (F);
      function Itp is new R.ITP (F);
      function Ridders is new R.Ridders (F);
      function Toms748 is new R.TOMS748 (F);
      procedure First (X : Wide; V, D : out Wide);
      procedure First (X : Wide; V, D : out Wide) is
      begin
         V := X;
         D := 1.0;
      end First;
      procedure Second (X : Wide; V, D, DD : out Wide);
      procedure Second (X : Wide; V, D, DD : out Wide) is
      begin
         First (X, V, D);
         DD := 0.0;
      end Second;
      function Newton is new R.Newton (First);
      function Halley is new R.Halley (Second);
      function Expand_Bracket is new R.Expand_Bracket (F);
      Names : constant String :=
        "|bisect|brent|chandrupatla|itp|ridders|toms748|newton|halley|"
        & "expand_bracket|";
      File  : File_Type;
      Count : Natural := 0;
      Seen  : array (Names'Range) of Boolean := [others => False];
   begin
      Assert
        (Bisect (-1.0, 1.0).Status = Ok
         and then Brent (-1.0, 1.0).Status = Ok
         and then Chandrupatla (-1.0, 1.0).Status = Ok
         and then Itp (-1.0, 1.0).Status = Ok
         and then Ridders (-1.0, 1.0).Status = Ok
         and then Toms748 (-1.0, 1.0).Status = Ok
         and then Newton (-1.0, 1.0, 0.0).Status = Ok
         and then Halley (-1.0, 1.0, 0.0).Status = Ok
         and then Expand_Bracket (-1.0, 1.0, 2.0, 0).Status = Ok,
         "Ada names");
      Open (File, In_File, "../src/lib.rs");
      while not End_Of_File (File) loop
         declare
            Line        : constant String := Get_Line (File);
            Start, Stop : Natural;
         begin
            if Index (Line, "pub use ") = 1
              and then Index (Line, "float::") = 0
              and then Index (Line, "options::") = 0
              and then Index (Line, "outcome::") = 0
            then
               Start := Index (Line, "::") + 2;
               for I in Start .. Line'Last loop
                  if Line (I) in 'a' .. 'z' | '0' .. '9' | '_' then
                     Start := I;
                     exit;
                  end if;
               end loop;
               while Start < Line'Last loop
                  Stop := Start;
                  while Stop <= Line'Last
                    and then Line (Stop) in 'a' .. 'z' | '0' .. '9' | '_'
                  loop
                     Stop := Stop + 1;
                  end loop;
                  Assert
                    (Index (Names, "|" & Line (Start .. Stop - 1) & "|") > 0,
                     "missing Ada port: " & Line (Start .. Stop - 1));
                  declare
                     Position : constant Natural :=
                       Index (Names, "|" & Line (Start .. Stop - 1) & "|");
                  begin
                     Assert (not Seen (Position), "duplicate Rust export");
                     Seen (Position) := True;
                  end;
                  Count := Count + 1;
                  Start := Stop;
                  while Start <= Line'Last
                    and then Line (Start) not in 'a' .. 'z' | '_'
                  loop
                     Start := Start + 1;
                  end loop;
               end loop;
            end if;
         end;
      end loop;
      Close (File);
      Assert (Count = 9, "Rust/Ada solver set");
   end Every_Rust_Function_Has_An_Ada_Subprogram;
   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Newton Halley and expansion");
   end Name;
   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Edges'Access, "safeguards and expansion errors");
      Register_Routine
        (T,
         Every_Rust_Function_Has_An_Ada_Subprogram'Access,
         "every Rust function has an Ada subprogram");
      Register_Routine (T, Check_Long'Access, "Long_Float routes");
      Register_Routine (T, Check_Float'Access, "Float routes");
   end Register_Tests;
end Test_Newton_Bracket;
