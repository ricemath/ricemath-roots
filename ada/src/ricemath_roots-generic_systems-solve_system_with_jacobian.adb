separate (Ricemath_Roots.Generic_Systems)
function Solve_System_With_Jacobian
  (X0 : Vector; O : System_Options := Default_Options) return System_Outcome
is
   function Run is new Solve (F, Jac, True);
begin
   return Run (X0, O);
end Solve_System_With_Jacobian;
