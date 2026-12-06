with Ada.Command_Line, Ada.Text_IO, Ada.Unchecked_Conversion;
with Ada.Exceptions;
with AUnit.Assertions, AUnit.Test_Fixtures, AUnit.Test_Caller;
with AUnit.Test_Suites, AUnit.Run, AUnit.Reporter.Text;
with Catalog, Generic_Replay, Interfaces;
with Ricemath_Roots.Generic_Roots;
with Ricemath_Roots_C.Solvers, Ricemath_Roots_C.Generic_Solvers;
with Ricemath_Roots.Long_Float_Roots, Ricemath_Roots.Float_Roots;

procedure Binding_Tests with SPARK_Mode => Off is
   --  AUnit, fixture I/O and non-finite callback inputs.
   use AUnit.Assertions;
   use Ricemath_Roots;
   use type Interfaces.Unsigned_64;
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   generic
      type Real is digits <>;
      with package R is new Generic_Roots (Real);
      with package B is new Ricemath_Roots_C.Generic_Solvers (Real, R);
      Path : String;
      Want, Derivatives : Positive;
   procedure Check;
   procedure Check is
      package G is new Generic_Replay (Real, R, "../tests/fixtures/" & Path);
      function Bits is new
        Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
      function From_Bits is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
      Nan    : constant Real := Real (From_Bits (16#7FC0_0000#));
      Counts : array (0 .. 8) of Natural := [others => 0];
      Equal  : Natural := 0;
      Mode   : Natural := 0;
      function F (X : Real) return Real;
      procedure Derivative (X : Real; Value, D1 : out Real);
      procedure Derivative (X : Real; Value, D1 : out Real) is
      begin
         Value := F (X);
         D1 := 2.0 * X;
      end Derivative;
      function F (X : Real) return Real is
      begin
         if Mode = 1 then
            raise Constraint_Error with "callback";
         end if;
         if Mode = 2 then
            return Nan;
         elsif Mode = 3 then
            return X * X - 2.0;
         end if;
         return X * X + 1.0;
      end F;
      function Inner (X : Real) return Real
      is (X - 0.25);
      function Solve_Inner is new B.Brent (Inner);
      function Nested (X : Real) return Real;
      function Nested (X : Real) return Real is
         Result : constant R.Root_Outcome := Solve_Inner (0.0, 1.0);
      begin
         Assert (Result.Status = Ok, "nested success");
         return X - Result.Root.Root;
      end Nested;
      function Solve_Nested is new B.Brent (Nested);
      procedure Second (X : Real; Value, D1, D2 : out Real);
      procedure Second (X : Real; Value, D1, D2 : out Real) is
      begin
         Derivative (X, Value, D1);
         D2 := 2.0;
      end Second;
      procedure Visit (C : G.Case_Data);
      procedure Visit (C : G.Case_Data) is
         P      : G.Probe := (C.P, 0);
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
         function N0 is new R.Bisect (F);
         function C0 is new B.Bisect (F);
         function N1 is new R.Brent (F);
         function C1 is new B.Brent (F);
         function N2 is new R.TOMS748 (F);
         function C2 is new B.TOMS748 (F);
         function N3 is new R.Chandrupatla (F);
         function C3 is new B.Chandrupatla (F);
         function N4 is new R.ITP (F);
         function C4 is new B.ITP (F);
         function N5 is new R.Ridders (F);
         function C5 is new B.Ridders (F);
         function N6 is new R.Newton (D1);
         function C6 is new B.Newton (D1);
         function N7 is new R.Halley (D2);
         function C7 is new B.Halley (D2);
         function N8 is new R.Expand_Bracket (F);
         function C8 is new B.Expand_Bracket (F);
         Has    : Boolean;
         Dummy  : Long_Float;
         pragma Unreferenced (Dummy);
         N, V   : R.Root_Outcome;
         En, Ec : R.Bracket_Outcome;
         use type R.Bracket_Info;
      begin
         Dummy := Catalog.D1 (C.P, Long_Float (C.A), Has);
         for Mode in Counts'Range loop
            if Mode not in 6 .. 7 or else (Has and then C.Row.Has_X0) then
               case Mode is
                  when 0      =>
                     N := N0 (C.A, C.B);
                     V := C0 (C.A, C.B);

                  when 1      =>
                     N := N1 (C.A, C.B);
                     V := C1 (C.A, C.B);

                  when 2      =>
                     N := N2 (C.A, C.B);
                     V := C2 (C.A, C.B);

                  when 3      =>
                     N := N3 (C.A, C.B);
                     V := C3 (C.A, C.B);

                  when 4      =>
                     N := N4 (C.A, C.B);
                     V := C4 (C.A, C.B);

                  when 5      =>
                     N := N5 (C.A, C.B);
                     V := C5 (C.A, C.B);

                  when 6      =>
                     N := N6 (C.A, C.B, C.X0);
                     V := C6 (C.A, C.B, C.X0);

                  when 7      =>
                     N := N7 (C.A, C.B, C.X0);
                     V := C7 (C.A, C.B, C.X0);

                  when others =>
                     En := N8 (C.A, C.B, 2.0, 60);
                     Ec := C8 (C.A, C.B, 2.0, 60);
                     Assert
                       (En.Status = Ok
                        and then Ec.Status = Ok
                        and then En.Bracket = Ec.Bracket,
                        "expansion");
                     N := N0 (En.Bracket.Lo, En.Bracket.Hi);
                     V := C0 (Ec.Bracket.Lo, Ec.Bracket.Hi);
               end case;
               Assert (N.Status = Ok and then V.Status = Ok, "success");
               declare
                  Wn : constant Long_Float :=
                    (if N.Root.Stop = Exact_Zero
                     then 0.0
                     else Long_Float (N.Root.Hi) - Long_Float (N.Root.Lo));
                  Wc : constant Long_Float :=
                    (if V.Root.Stop = Exact_Zero
                     then 0.0
                     else Long_Float (V.Root.Hi) - Long_Float (V.Root.Lo));
                  S  : constant Long_Float :=
                    2.0
                    * Long_Float'Max
                        (abs C.Row.Root * Long_Float (Real'Model_Epsilon),
                         Long_Float'Scaling
                           (1.0, Real'Model_Emin - Real'Machine_Mantissa));
               begin
                  Assert
                    (N.Root.Stop = V.Root.Stop
                     and then abs (Long_Float (N.Root.Root)
                                   - Long_Float (V.Root.Root))
                              <= Wn + Wc + 2.0 * C.Row.Halfwidth + 2.0 * S,
                     "agreement " & Integer'Image (Mode));
                  if Bits (Long_Float (N.Root.Root))
                    = Bits (Long_Float (V.Root.Root))
                  then
                     Equal := Equal + 1;
                  end if;
               end;
               Counts (Mode) := Counts (Mode) + 1;
            end if;
         end loop;
      end Visit;
      procedure Read_All is new G.Read_Rows (Visit);
      function Native is new R.Brent (F);
      function Bound is new B.Brent (F);
      N, V   : R.Root_Outcome;
      use type R.Error_Info;
      function Bound_Newton is new B.Newton (Derivative);
      function Bound_Halley is new B.Halley (Second);
      function Native_Expand is new R.Expand_Bracket (F);
      function Bound_Expand is new B.Expand_Bracket (F);
      O      : R.Options := R.Default_Options;
   begin
      Read_All;
      for M in Counts'Range loop
         Assert
           (Counts (M) = (if M in 6 .. 7 then Derivatives else Want),
            "row coverage");
      end loop;
      Ada.Text_IO.Put_Line (Path & " equal root bits:" & Equal'Image);
      N := Native (-1.0, 1.0);
      V := Bound (-1.0, 1.0);
      Assert
        (N.Status = No_Sign_Change
         and then V.Status = N.Status
         and then V.Error = N.Error,
         "sign fields");
      N := Native (Nan, 1.0);
      V := Bound (Nan, 1.0);
      Assert
        (N.Status = Invalid_Input
         and then V.Status = N.Status
         and then V.Error = N.Error,
         "invalid reason");
      --  Given invalid options, when bound, then preserve each Rust reason.
      for Why in Bad_Xtol .. Bad_Max_Iter loop
         O := R.Default_Options;
         case Why is
            when Bad_Xtol     =>
               O.Xtol := Nan;

            when Bad_Rtol     =>
               O.Rtol := -1.0;

            when Bad_Max_Iter =>
               O.Max_Iter := 0;
         end case;
         N := Native (-1.0, 1.0, O);
         V := Bound (-1.0, 1.0, O);
         Assert
           (V.Status = Invalid_Input
            and then N.Status = V.Status
            and then V.Error = N.Error,
            "option reason");
      end loop;
      --  Given nonfinite values, when bound, then preserve their location.
      Mode := 2;
      N := Native (-1.0, 1.0);
      V := Bound (-1.0, 1.0);
      Assert
        (V.Status = Non_Finite_Value
         and then N.Status = V.Status
         and then V.Error.X = N.Error.X
         and then V.Error.Value /= V.Error.Value,
         "nonfinite fields");
      --  Given a small budget, when exhausted, then preserve partial fields.
      Mode := 3;
      O := R.Default_Options;
      O.Max_Iter := 1;
      N := Native (0.0, 2.0, O);
      V := Bound (0.0, 2.0, O);
      Assert
        (V.Status = Iteration_Limit
         and then N.Status = V.Status
         and then V.Error = N.Error,
         "iteration fields");
      declare
         N : constant R.Bracket_Outcome := Native_Expand (0.0, 1.0, 1.0, 1);
         V : constant R.Bracket_Outcome := Bound_Expand (0.0, 1.0, 1.0, 1);
      begin
         Assert
           (V.Status = Invalid_Input
            and then N.Status = V.Status
            and then V.Error = N.Error,
            "factor reason");
      end;
      --  Given nested binding calls, when evaluated, then retain each ctx.
      V := Solve_Nested (0.0, 1.0);
      Assert (V.Status = Ok and then V.Root.Root = 0.25, "nested context");
      --  Given raising callbacks, when C returns, then reraise the occurrence.
      Mode := 1;
      for Kind in 0 .. 2 loop
         begin
            case Kind is
               when 0 =>
                  V := Bound (-1.0, 1.0);

               when 1 =>
                  V := Bound_Newton (-1.0, 1.0, 0.0);

               when 2 =>
                  V := Bound_Halley (-1.0, 1.0, 0.0);
            end case;
            Assert (False, "exception missing");
         exception
            when E : Constraint_Error =>
               Assert
                 (Ada.Exceptions.Exception_Message (E) = "callback",
                  "exception occurrence");
         end;
      end loop;
      Mode := 0;
      V := Bound (-1.0, 1.0);
      Assert (V.Status = No_Sign_Change, "context after exception");
   end Check;
   procedure Check_Long is new
     Check
       (Long_Float,
        Long_Float_Roots,
        Ricemath_Roots_C.Solvers.Long_Float_Roots,
        "problems.tsv",
        204,
        157);
   procedure Check_Float is new
     Check
       (Float,
        Float_Roots,
        Ricemath_Roots_C.Solvers.Float_Roots,
        "problems_f32.tsv",
        193,
        147);
   procedure Z_Checks (T : in out Test);
   procedure Z_Checks (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Check_Long;
      Check_Float;
   end Z_Checks;
   package Caller is new AUnit.Test_Caller (Test);
   function Z_Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Z_Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test
        (Caller.Create ("binding agreement and errors", Z_Checks'Access));
      return S;
   end Z_Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Z_Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Binding_Tests;
