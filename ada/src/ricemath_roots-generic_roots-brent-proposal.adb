separate (Ricemath_Roots.Generic_Roots.Brent)
--  Inverse quadratic or secant proposal on scaled ordinates.
function Proposal return Real is
   Scale : constant Real := Fmax (Fmax (abs Fa, abs Fb), abs Fc);
   Ya    : constant Real := Fa / Scale;
   Yb    : constant Real := Fb / Scale;
   Yc    : constant Real := Fc / Scale;
begin
   return
     (if Xa = Xc
      then (Xc - Xb) * (Yb / (Yb - Yc))
      else
        (Xa - Xb)
        * (Yb / (Yb - Ya))
        * (Yc / (Yc - Ya))
        + (Xc - Xb) * (Yb / (Yb - Yc)) * (Ya / (Ya - Yc)));
end Proposal;
