separate (Ricemath_Roots.Generic_Roots)
function Halley
  (A, B, X0 : Real; O : Options := Default_Options) return Root_Outcome
is
   function Solve is new Newton_Loop (F);
begin
   return Solve (A, B, X0, O);
end Halley;
