separate (Ricemath_Roots.Generic_Polynomial_Core)
procedure Sweeps
  (C        : Real_Array;
   Z        : in out Complex_Array;
   Flags    : in out Real_Array;
   Max_Iter : Interfaces.Unsigned_32;
   Result   : out Outcome)
is
   Worst          : Real;
   All_Done, Done : Boolean;
   Nk, P, Dp      : Complex;
   B              : Real;
   Evals          : Interfaces.Unsigned_64;
   It             : Interfaces.Unsigned_64 := 0;
   Finished       : Boolean := False;
begin
   Flags := [others => 0.0];
   Worst := 0.0;
   It := 0;
   while not Finished and then It <= Interfaces.Unsigned_64 (Max_Iter) loop
      All_Done := True;
      Worst := 0.0;
      for K in 0 .. Z'Length - 1 loop
         if Flags (Flags'First + K) = 0.0 then
            Newton_Ratio (C, Z (Z'First + K), Nk, Done);
            if Done then
               Flags (Flags'First + K) := 1.0;
            else
               All_Done := False;
               Horner (C, False, Z (Z'First + K), P, Dp, B);
               Worst := Real'Max (Worst, Cabs (P));
               if It < Interfaces.Unsigned_64 (Max_Iter) then
                  Aberth_Step (Z, Z'First + K, Nk);
               end if;
            end if;
         end if;
      end loop;
      if All_Done then
         Result := (Ok, (others => <>), Interfaces.Unsigned_32 (It));
         Finished := True;
      end if;
      It := It + 1;
   end loop;
   if not Finished then
      Evals :=
        Interfaces.Unsigned_64'Min
          (Interfaces.Unsigned_64 (Max_Iter)
           * Interfaces.Unsigned_64 (Z'Length),
           Interfaces.Unsigned_64 (Interfaces.Unsigned_32'Last));
      Result :=
        Fail
          (Error_Info'
             (Iteration_Limit,
              Worst,
              0.0,
              0.0,
              Max_Iter,
              Interfaces.Unsigned_32 (Evals)));
   end if;
end Sweeps;
