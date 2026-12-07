separate (Ricemath_Roots.Generic_Roots)
function Quadratic_Root
  (Lx, Ly, Hx, Hy, Dx, Dy : Real; Steps : Positive) return Real
is
   use Ops;
   Scale : constant Real := Fmax (abs Ly, Fmax (abs Hy, abs Dy));
   Fa    : constant Real := Ly / Scale;
   Fb    : constant Real := Hy / Scale;
   Fd    : constant Real := Dy / Scale;
   Td    : constant Real := (Dx - Lx) / (Hx - Lx);
   Slope : constant Real := Fb - Fa;
   Curve : constant Real := ((Fd - Fb) / (Td - 1.0) - Slope) / Td;
   T     : Real := (if Opposite_Signs (Curve, Fa) then 1.0 else 0.0);
begin
   for J in 1 .. Steps loop
      T :=
        T
        - (Fa + T * (Slope + Curve * (T - 1.0)))
          / (Slope + Curve * (2.0 * T - 1.0));
   end loop;
   return (1.0 - T) * Lx + T * Hx;
end Quadratic_Root;
