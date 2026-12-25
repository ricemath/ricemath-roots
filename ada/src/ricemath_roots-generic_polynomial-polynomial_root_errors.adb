separate (Ricemath_Roots.Generic_Polynomial)
procedure Polynomial_Root_Errors
  (Coefficients : Real_Array;
   Roots        : Complex_Array;
   Errors       : out Real_Array;
   Result       : out Outcome)
is
   N     : constant Natural := Coefficients'Length - 1;
   Ratio : Complex;
   Done  : Boolean;
   Inf   : Real := Real'Last;
begin
   Inf := Inf * 2.0;
   Errors := [others => 0.0];
   Result := (Ok, (others => <>), 0);
   if N = 0 or else Roots'Length /= N or else Errors'Length /= N then
      Result := Fail (Bad_Error_Lengths);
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
   for K in 0 .. N - 1 loop
      Newton_Ratio (Coefficients, Roots (Roots'First + K), Ratio, Done);
      declare
         Size : constant Real := Cabs (Ratio);
      begin
         Errors (Errors'First + K) :=
           (if Size /= Size then Inf else Real (N) * Size);
      end;
   end loop;
end Polynomial_Root_Errors;
