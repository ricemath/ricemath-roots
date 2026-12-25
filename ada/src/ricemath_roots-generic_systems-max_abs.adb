separate (Ricemath_Roots.Generic_Systems)
function Max_Abs (A : Vector; N : Natural) return Real is
   M : Real := 0.0;
begin
   for I in 1 .. N loop
      if abs A (I) > M then
         M := abs A (I);
      end if;
   end loop;
   return M;
end Max_Abs;
