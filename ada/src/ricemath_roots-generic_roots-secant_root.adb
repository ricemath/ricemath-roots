separate (Ricemath_Roots.Generic_Roots)
function Secant_Root (Lx, Ly, Hx, Hy : Real) return Real is
   use Ops;
   Scale : constant Real := Fmax (abs Ly, abs Hy);
   Fa    : constant Real := Ly / Scale;
   Fb    : constant Real := Hy / Scale;
   T     : constant Real := -Fa / (Fb - Fa);
begin
   return (1.0 - T) * Lx + T * Hx;
end Secant_Root;
