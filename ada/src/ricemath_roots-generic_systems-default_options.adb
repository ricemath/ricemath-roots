separate (Ricemath_Roots.Generic_Systems)
function Default_Options return System_Options is
begin
   return
     (F_Tol     => Rmax (1.0E-10, 32.0 * Eps),
      X_Tol     => 8.0 * Eps,
      Max_Evals => 10_000,
      Has_Scale => False,
      Has_Step  => False,
      Scale     => [others => 1.0],
      Step      => [others => 1.0]);
end Default_Options;
