separate (Ricemath_Roots.Generic_Roots)
function Newton
  (A, B, X0 : Real; O : Options := Default_Options) return Root_Outcome
is
   procedure Adapt (X : Real; Value, D1, D2 : out Real);
   procedure Adapt (X : Real; Value, D1, D2 : out Real) is
   begin
      F (X, Value, D1);
      D2 := 0.0;
   end Adapt;
   function Solve is new Newton_Loop (Adapt);
begin
   return Solve (A, B, X0, O);
end Newton;
