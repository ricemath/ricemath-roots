separate (Ricemath_Roots.Generic_Systems.Solve.Check)
function Positive_Finite (V : Vector; N : Natural) return Boolean is
   Ok_All : Boolean := True;
begin
   for I in 1 .. N loop
      if not Is_Finite (V (I)) or else V (I) <= 0.0 then
         Ok_All := False;
      end if;
   end loop;
   return Ok_All;
end Positive_Finite;
