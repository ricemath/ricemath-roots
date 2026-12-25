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
   elsif N = 0
     or else Roots'Length /= N
     or else Work'Length < Polynomial_Roots_Work_Len (N)
   then
      Result := Fail (Bad_Lengths);
   elsif not Valid_Polynomial (Coefficients) then
      Result := Fail (Bad_Polynomial);
   else
      while Coefficients (Coefficients'First + S) = 0.0 loop
         S := S + 1;
      end loop;
      for I in N - S .. N - 1 loop
         Roots (Roots'First + I) := (0.0, 0.0);
      end loop;
      if S < N then
         Solve_Nonzero
           (Coefficients (Coefficients'First + S .. Coefficients'Last),
            Roots,
            Work,
            O.Max_Iter,
            Result);
      end if;
   end if;
end Polynomial_Roots;
