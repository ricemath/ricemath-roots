with Ada.Strings.Fixed;
with Ada.Text_IO; use Ada.Text_IO;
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
   function Field (Line : String; N : Positive; Sep : Character := ASCII.HT)
      return String;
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
      H : constant Long_Float := C.Halfwidth;
      S : constant Long_Float := 2.0 * Long_Float'Max
        (abs C.Oracle * Long_Float (Real'Model_Epsilon),
         Long_Float (Real'Scaling (1.0, Real'Model_Emin - 1)) *
           Long_Float (Real'Model_Epsilon));
      type References is array (1 .. 2) of Unbounded_String;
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
      if abs (X - C.Oracle) > W + H + S then
         return "O: oracle distance";
      end if;
      for Ref of References'(C.Brentq, C.Toms748) loop
         if Ref /= "-" then
            declare
               Y : constant Long_Float := Long_Float'Value (To_String (Ref));
            begin
               if abs (X - Y) > W + 2.0 * H + 8.0 * 2.0 ** (-52) * abs Y + S
               then
                  return "X: scipy distance";
               end if;
            end;
         end if;
      end loop;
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
   function Field (Line : String; N : Positive; Sep : Character := ASCII.HT)
      return String is
      First : Positive := Line'First;
      Count : Positive := 1;
   begin
      for I in Line'First .. Line'Last + 1 loop
         if I > Line'Last or else Line (I) = Sep then
            if Count = N then
               return Line (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      raise Constraint_Error with "missing fixture field";
   end Field;
   procedure Read_Rows is
      File : File_Type;
      Header : Boolean := False;
   begin
      Open (File, In_File, Fixture_Path);
      while not End_Of_File (File) loop
         declare
            Line : constant String := Get_Line (File);
            C : Case_Data;
            function Col (N : Positive) return String is (Field (Line, N));
            function Num (N : Positive) return Long_Float is
              (Long_Float'Value (Col (N)));
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               if not Header then
                  Assert (Col (1) = "id" and then Col (11) = "halfwidth",
                          "fixture columns");
                  Header := True;
               else
                  C.Id := To_Unbounded_String (Col (1));
                  C.Family := To_Unbounded_String (Col (2));
                  if Catalog.Known (Col (2)) then
                     C.P.Family := Catalog.Family_Name'Value (Col (2));
                  end if;
                  if Col (3) /= "-" then
                     C.P.Count := (if Ada.Strings.Fixed.Index
                       (Col (3), ",") = 0 then 1 else 2);
                     for I in 1 .. C.P.Count loop
                        C.P.Params (I) := Long_Float'Value
                          (Field (Col (3), I, ','));
                     end loop;
                  end if;
                  C.A := Real (Num (4));
                  C.B := Real (Num (5));
                  C.Has_X0 := Col (6) /= "-";
                  if C.Has_X0 then
                     C.X0 := Real (Num (6));
                  end if;
                  C.Oracle := Num (7);
                  C.Brentq := To_Unbounded_String (Col (9));
                  C.Toms748 := To_Unbounded_String (Col (10));
                  C.Halfwidth := Num (11);
                  Visit (C);
               end if;
            end if;
         end;
      end loop;
      Close (File);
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
            Append (Failures, To_String (C.Id) & ": " & Message & ASCII.LF);
         end Fail;
      begin
         if not Catalog.Known (To_String (C.Family)) then
            Fail ("unknown family " & To_String (C.Family));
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
