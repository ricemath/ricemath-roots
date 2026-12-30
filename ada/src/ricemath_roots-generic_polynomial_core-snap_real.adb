separate (Ricemath_Roots.Generic_Polynomial_Core)
procedure Snap_Real
  (C : Real_Array; Z : in out Complex_Array; Flags : in out Real_Array)
is
   Ratio, Rk, Rj, Base : Complex;
   Done                : Boolean;
   Best                : Integer;
   Best_Dist, Dist     : Real;
   Z0                  : constant Natural := Z'First;
   F0                  : constant Natural := Flags'First;
begin
   for K in 0 .. Z'Length - 1 loop
      if Z (Z0 + K).Im /= 0.0 then
         Newton_Ratio (C, (Z (Z0 + K).Re, 0.0), Ratio, Done);
         if Done then
            Z (Z0 + K) := (Z (Z0 + K).Re, 0.0);
         end if;
      end if;
      Flags (F0 + K) := 0.0;
   end loop;
   for K in 0 .. Z'Length - 1 loop
      if Z (Z0 + K).Im > 0.0 and then Flags (F0 + K) = 0.0 then
         Best := -1;
         Best_Dist := 0.0;
         for J in 0 .. Z'Length - 1 loop
            if Z (Z0 + J).Im < 0.0 and then Flags (F0 + J) = 0.0 then
               Dist :=
                 Cabs
                   ((Z (Z0 + J).Re - Z (Z0 + K).Re,
                     Z (Z0 + J).Im + Z (Z0 + K).Im));
               if Best < 0 or else Dist < Best_Dist then
                  Best := J;
                  Best_Dist := Dist;
               end if;
            end if;
         end loop;
         if Best >= 0 then
            Newton_Ratio (C, Z (Z0 + K), Rk, Done);
            Newton_Ratio (C, Z (Z0 + Best), Rj, Done);
            Base :=
              (if Cabs (Rk) <= Cabs (Rj)
               then Z (Z0 + K)
               else (Z (Z0 + Best).Re, -Z (Z0 + Best).Im));
            Z (Z0 + K) := Base;
            Z (Z0 + Best) := (Base.Re, -Base.Im);
            Flags (F0 + K) := 1.0;
            Flags (F0 + Best) := 1.0;
         end if;
      end if;
   end loop;
end Snap_Real;
