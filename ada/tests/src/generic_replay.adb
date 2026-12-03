with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Unchecked_Conversion;
with AUnit.Assertions; use AUnit.Assertions;
package body Generic_Replay with SPARK_Mode => Off is
   --  File reading and AUnit reporting require external state.
   use Ricemath_Roots;
   use type Counter;
   function Bits is new Ada.Unchecked_Conversion
     (Long_Float, Interfaces.Unsigned_64);
   use type Interfaces.Unsigned_64;
   function Bisection_Bound (C : Case_Data) return Counter is
      use Ada.Numerics.Long_Elementary_Functions;
      W : constant Long_Float := abs (Long_Float (C.B) - Long_Float (C.A));
   begin
      return 2 + Counter (Long_Float'Max (0.0, Long_Float'Ceiling
        (Log (W / Long_Float (Roots.Default_Options.Xtol), 2.0))));
   end Bisection_Bound;
   function Check (C : Case_Data; O : Roots.Options; R : Roots.Root_Info)
      return String is
      X : constant Long_Float := Long_Float (R.Root);
      function Value (V : Real) return Real is
        (Real (Catalog.F (C.P, Long_Float (V))));
      function Finite (V : Real) return Boolean is
        (V >= -Real'Last and then V <= Real'Last);
      W : constant Long_Float := (if R.Stop = Exact_Zero then 0.0 else
                                  Long_Float (R.Hi) - Long_Float (R.Lo));
      H : constant Long_Float := C.Row.Halfwidth;
      S : constant Long_Float := 2.0 * Long_Float'Max
        (abs C.Row.Root * Long_Float (Real'Model_Epsilon),
         Long_Float (Real'Scaling (1.0, Real'Model_Emin - 1)) *
           Long_Float (Real'Model_Epsilon));
      Sign : Boolean;
   begin
      if not (Finite (R.Root) and then Finite (R.Lo) and then Finite (R.Hi)
              and then R.Lo <= R.Root and then R.Root <= R.Hi)
      then
         return "P: root outside finite bracket";
      end if;
      if Bits (Long_Float (R.Value)) /= Bits (Long_Float (Value (R.Root)))
      then
         return "P: value differs from f(root)";
      end if;
      Sign := Value (R.Lo) = 0.0 or else Value (R.Hi) = 0.0 or else
        ((Value (R.Lo) < 0.0) /= (Value (R.Hi) < 0.0));
      if (case R.Stop is
         when Exact_Zero => Value (R.Root) /= 0.0,
         when Tolerance => not Sign or else
           not Roots.Converged (O, R.Lo, R.Hi, R.Root),
         when No_Progress => not Sign or else
           not (R.Hi = R.Lo or else R.Hi = Real'Adjacent (R.Lo, Real'Last)))
      then
         return "P: stop rule";
      end if;
      if abs (X - C.Row.Root) > W + H + S then
         return "O: oracle distance";
      end if;
      if (C.Row.Has_Brentq and then abs (X - C.Row.X_Brentq) >
          W + 2.0 * H + 8.0 * 2.0 ** (-52) * abs C.Row.X_Brentq + S)
        or else (C.Row.Has_Toms748 and then abs (X - C.Row.X_Toms748) >
          W + 2.0 * H + 8.0 * 2.0 ** (-52) * abs C.Row.X_Toms748 + S)
      then
         return "X: scipy distance";
      end if;
      return "";
   end Check;
   procedure D1 (P : in out Probe; X : Real; V, D : out Real) is
      Has : Boolean;
   begin
      V := F (P, X);
      D := Real (Catalog.D1 (P.P, Long_Float (X), Has));
      Assert (Has, "family has no derivatives");
   end D1;
   procedure D2 (P : in out Probe; X : Real; V, D, DD : out Real) is
      Has : Boolean;
   begin
      D1 (P, X, V, D);
      DD := Real (Catalog.D2 (P.P, Long_Float (X), Has));
      Assert (Has, "family has no derivatives");
   end D2;
   function F (P : in out Probe; X : Real) return Real is
   begin
      P.Calls := P.Calls + 1;
      return Real (Catalog.F (P.P, Long_Float (X)));
   end F;
   procedure Read_Rows is
   begin
      for Row of Fixtures.Rows (Fixture_Path) loop
         declare
            C : Case_Data := (Row, (Catalog.F1, [others => 0.0], 0),
                              Real (Row.A), Real (Row.B), Real (Row.X0));
         begin
            if Catalog.Known (Fixtures.Text.To_String (Row.Family)) then
               C.P.Family := Catalog.Family_Name'Value
                 (Fixtures.Text.To_String (Row.Family));
            end if;
            C.P.Count := Natural (Row.Params.Length);
            for I in 1 .. C.P.Count loop
               C.P.Params (I) := Row.Params (I);
            end loop;
            Visit (C);
         end;
      end loop;
   end Read_Rows;
   procedure Replay (Result : out Report) is
      Failures : Unbounded_String;
      O : constant Roots.Options := Roots.Default_Options;
      procedure Visit (C : Case_Data);
      procedure Visit (C : Case_Data) is
         P : Probe := (C.P, 0);
         R : Roots.Root_Outcome;
         Run : Boolean;
         procedure Fail (Message : String);
         procedure Fail (Message : String) is
         begin
            Append (Failures, Fixtures.Text.To_String (C.Row.Id) & ": " &
                    Message & ASCII.LF);
         end Fail;
      begin
         if not Catalog.Known (Fixtures.Text.To_String (C.Row.Family)) then
            Fail ("unknown family " & Fixtures.Text.To_String (C.Row.Family));
            return;
         end if;
         Solver (C, P, O, R, Run);
         if not Run then
            Result.Skipped := Result.Skipped + 1;
            return;
         end if;
         Result.Rows := Result.Rows + 1;
         if R.Status /= Ok then
            Fail ("solver error: " & Status_Kind'Image (R.Status));
            return;
         end if;
         declare
            Message : constant String := Check (C, O, R.Root);
         begin
            if Message /= "" then
               Fail (Message);
            end if;
         end;
         if R.Root.Iterations > O.Max_Iter or else
           R.Root.Evaluations /= P.Calls or else R.Root.Evaluations > Bound (C)
         then
            Fail ("iteration or evaluation count");
         end if;
         Result.Evaluations := Result.Evaluations +
           Long_Long_Integer (R.Root.Evaluations);
      end Visit;
      procedure Read_All is new Read_Rows (Visit);
   begin
      Result := (0, 0, 0);
      Read_All;
      Assert (Result.Rows > 0 and then Length (Failures) = 0,
              "replay (fails if all skipped): " & To_String (Failures));
   end Replay;
end Generic_Replay;
