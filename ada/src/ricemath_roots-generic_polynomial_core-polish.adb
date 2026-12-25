separate (Ricemath_Roots.Generic_Polynomial_Core)
function Polish (X0, B, C, D : Real) return Real is
   X             : Real := X0;
   F, Df, Nx, Nf : Real;
begin
   for Step in 1 .. 2 loop
      F := ((X + B) * X + C) * X + D;
      Df := (3.0 * X + 2.0 * B) * X + C;
      Nx := X - F / Df;
      Nf := ((Nx + B) * Nx + C) * Nx + D;
      if Is_Finite (Nx) and then abs Nf <= abs F then
         X := Nx;
      end if;
   end loop;
   return X;
end Polish;
