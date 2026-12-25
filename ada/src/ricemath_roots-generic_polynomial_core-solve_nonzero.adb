separate (Ricemath_Roots.Generic_Polynomial_Core)
procedure Solve_Nonzero
  (C        : Real_Array;
   Roots    : in out Complex_Array;
   Work     : in out Real_Array;
   Max_Iter : Interfaces.Unsigned_32;
   Result   : in out Outcome)
is
   M  : constant Natural := C'Length - 1;
   W0 : constant Natural := Work'First;
   R0 : constant Natural := Roots'First;
begin
   if M = 1 then
      Roots (R0) := (-C (C'First) / C (C'First + 1), 0.0);
   else
      Start_Values
        (C,
         Roots (R0 .. R0 + M - 1),
         Work (W0 .. W0 + M),
         Work (W0 + M + 1 .. W0 + 2 * M + 1));
      Sweeps
        (C,
         Roots (R0 .. R0 + M - 1),
         Work (W0 + 2 * M + 2 .. W0 + 3 * M + 2),
         Max_Iter,
         Result);
      if Result.Status = Ok then
         Snap_Real
           (C,
            Roots (R0 .. R0 + M - 1),
            Work (W0 + 2 * M + 2 .. W0 + 3 * M + 2));
      end if;
   end if;
end Solve_Nonzero;
