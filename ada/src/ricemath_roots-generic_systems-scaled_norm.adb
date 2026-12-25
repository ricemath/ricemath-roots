separate (Ricemath_Roots.Generic_Systems)
function Scaled_Norm (W : Workspace) return Real is
   S : Real := 0.0;
   Q : Real;
begin
   for I in 1 .. W.N loop
      Q := W.X (I) / W.Sc (I);
      S := S + Q * Q;
   end loop;
   return Sqrt (S);
end Scaled_Norm;
