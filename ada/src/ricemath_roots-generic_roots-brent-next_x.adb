separate (Ricemath_Roots.Generic_Roots.Brent)
function Next_X (Half, Min_Step : Real) return Real is
   X : Real :=
     Xb
     + (if abs Step < Min_Step then Copy_Sign (Min_Step, Half) else Step);
begin
   if X = Xb then
      X := (if Xb < Xc then Next_Up (Xb) else Next_Down (Xb));
   end if;
   --  Also handles overflow in the arithmetic of an interpolation.
   return (if Lo < X and then X < Hi then X else Midpoint (Xb, Xc));
end Next_X;
