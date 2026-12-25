separate (Ricemath_Roots.Generic_Systems)
function Dot (A, B : Vector; N : Natural) return Real is
   S : Real := 0.0;
begin
   for I in 1 .. N loop
      S := S + A (I) * B (I);
   end loop;
   return S;
end Dot;
