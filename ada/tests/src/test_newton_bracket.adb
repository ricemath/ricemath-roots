with Ada.Text_IO, Ada.Strings.Fixed, Ada.Unchecked_Conversion;
with AUnit.Assertions; use AUnit.Assertions;
with Catalog, Generic_Replay, Interfaces; use Interfaces;
with Ricemath_Roots.Generic_Roots; use Ricemath_Roots;
package body Test_Newton_Bracket with SPARK_Mode => Off is
   --  Stateful callbacks, IEEE inputs and source I/O require free arithmetic.
   generic
      type Real is digits <>;
      Path : String; Want : Positive;
   procedure Check (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T); package R is new Generic_Roots (Real);
      package G is new Generic_Replay (Real, R, "../tests/fixtures/" & Path);
      Mode : Natural := 0; Baseline, Expansion : Long_Long_Integer := 0;
      Report : G.Report;
      procedure Solver (C : G.Case_Data; P : in out G.Probe; O : R.Options;
         Result : out R.Root_Outcome; Run : out Boolean);
      procedure Solver (C : G.Case_Data; P : in out G.Probe; O : R.Options;
         Result : out R.Root_Outcome; Run : out Boolean) is
         function F (X : Real) return Real is (G.F (P, X));
         procedure D1 (X : Real; V, D : out Real);
         procedure D1 (X : Real; V, D : out Real) is
         begin G.D1 (P, X, V, D); end D1;
         procedure D2 (X : Real; V, D, DD : out Real);
         procedure D2 (X : Real; V, D, DD : out Real) is
         begin G.D2 (P, X, V, D, DD); end D2;
         function N is new R.Newton (D1); function H is new R.Halley (D2);
         function B is new R.Bisect (F); function E is new R.Expand_Bracket (F);
         Has : Boolean; Dummy : Long_Float;
         pragma Unreferenced (Dummy);
         Root, Left, Right, D, Centre, A, Z, Fa, Fb : Real;
         Br : R.Bracket_Outcome;
      begin
         Run := True;
         if Mode < 3 then
            Dummy := Catalog.D1 (C.P, Long_Float (C.A), Has);
            Run := Has and then C.Row.Has_X0;
            if not Run then return; end if;
            Result := (case Mode is when 0 => B (C.A, C.B, O),
               when 1 => N (C.A, C.B, C.X0, O),
               when others => H (C.A, C.B, C.X0, O));
         else
            Root := Real (C.Row.Root); Left := Root - C.A;
            Right := C.B - Root; D := Real'Min (Left, Right);
            Run := D > 0.0 and then D <= Real'Last;
            if not Run then return; end if;
            Centre := Root + (if Left < Right then D / 4.0 else -D / 4.0);
            A := Centre - D / 64.0; Z := Centre + D / 64.0;
            Fa := Real (Catalog.F (C.P, Long_Float (A)));
            Fb := Real (Catalog.F (C.P, Long_Float (Z)));
            Run := A /= Z and then Fa /= 0.0 and then Fb /= 0.0
               and then (Fa < 0.0) = (Fb < 0.0) and then not
               (Long_Float (A) <= C.Row.Root
                and then C.Row.Root <= Long_Float (Z));
            if not Run then return; end if;
            Br := E (A, Z, 2.0, 60);
            Assert (Br.Status = Ok, "expansion status");
            Assert (Br.Bracket.Evaluations = P.Calls and then P.Calls <= 122
               and then Br.Bracket.Lo >= C.A and then Br.Bracket.Hi <= C.B
               and then Long_Float (Br.Bracket.Lo) <= C.Row.Root
               and then C.Row.Root <= Long_Float (Br.Bracket.Hi)
               and then Br.Bracket.F_Lo = Real
                 (Catalog.F (C.P, Long_Float (Br.Bracket.Lo)))
               and then Br.Bracket.F_Hi = Real
                 (Catalog.F (C.P, Long_Float (Br.Bracket.Hi))), "expansion P O");
            Expansion := Expansion + Long_Long_Integer (P.Calls);
            Result := B (Br.Bracket.Lo, Br.Bracket.Hi, O);
            if Result.Status = Ok then Result.Root.Evaluations :=
               Result.Root.Evaluations + Br.Bracket.Evaluations; end if;
         end if;
      end Solver;
      function Bound (C : G.Case_Data) return G.Counter is
        (if Mode = 0 then G.Bisection_Bound (C)
         elsif Mode = 3 then 122 + G.Bisection_Bound (C)
         else 2 * G.Bisection_Bound (C) + 1);
      procedure Replay is new G.Replay (Solver, Bound);
   begin
      for M in 0 .. 3 loop Mode := M; Replay (Report);
         if M = 0 then Baseline := Report.Evaluations;
         elsif M < 3 then Assert (Report.Rows = Want
            and then Report.Evaluations < Baseline, "derivative rows/total");
         else Assert (Expansion < Baseline, "expansion total"); end if;
      end loop;
   end Check;
   procedure Check_Long is new Check (Long_Float, "problems.tsv", 157);
   procedure Check_Float is new Check (Float, "problems_f32.tsv", 147);
   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin return AUnit.Format ("Newton Halley and expansion"); end Name;
   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Check_Long'Access, "Long_Float routes");
      Register_Routine (T, Check_Float'Access, "Float routes");
   end Register_Tests;
end Test_Newton_Bracket;
