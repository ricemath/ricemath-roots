separate (Ricemath_Roots.Generic_Polynomial)
procedure Polynomial_Roots
  (Coefficients : Real_Array;
   Roots        : in out Complex_Array;
   Work         : in out Real_Array;
   O            : Options := Solver.Default_Options;
   Result       : out Outcome)
is
   N : constant Natural := Coefficients'Length - 1;
   S : Natural := 0;
   V : constant Solver.Validation_Result := Solver.Validate (O);
begin
   Result := (Ok, (others => <>), 0);
   if not V.Valid then
      Result := Fail (V.Reason);
      return;
   end if;
   if N = 0
     or else Roots'Length /= N
     or else Work'Length < Polynomial_Roots_Work_Len (N)
   then
      Result := Fail (Bad_Lengths);
      return;
   end if;
   for X of Coefficients loop
      if not Is_Finite (X) then
         Result := Fail (Bad_Polynomial);
         return;
      end if;
   end loop;
   if Coefficients (Coefficients'Last) = 0.0 then
      Result := Fail (Bad_Polynomial);
      return;
   end if;
   while Coefficients (Coefficients'First + S) = 0.0 loop
      S := S + 1;
   end loop;
   declare
      M  : constant Natural := N - S;
      W0 : constant Natural := Work'First;
      R0 : constant Natural := Roots'First;
   begin
      for I in M .. N - 1 loop
         Roots (R0 + I) := (0.0, 0.0);
      end loop;
      if M = 0 then
         return;
      end if;
      declare
         C : Real_Array renames
           Coefficients (Coefficients'First + S .. Coefficients'Last);
      begin
         if M = 1 then
            Roots (R0) := (-C (C'First) / C (C'First + 1), 0.0);
            return;
         end if;
         Start_Values
           (C,
            Roots (R0 .. R0 + M - 1),
            Work (W0 .. W0 + M),
            Work (W0 + M + 1 .. W0 + 2 * M + 1));
         Sweeps
           (C,
            Roots (R0 .. R0 + M - 1),
            Work (W0 + 2 * M + 2 .. W0 + 3 * M + 2),
            O.Max_Iter,
            Result);
         if Result.Status = Ok then
            Snap_Real
              (C,
               Roots (R0 .. R0 + M - 1),
               Work (W0 + 2 * M + 2 .. W0 + 3 * M + 2));
         end if;
      end;
   end;
end Polynomial_Roots;
