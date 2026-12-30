separate (Ricemath_Roots.Generic_Systems)
function Solve_System
  (X0 : Vector; O : System_Options := Default_Options) return System_Outcome
is
   procedure No_Jac (X : Vector; Jx : out Vector; Allowed : out Boolean);
   procedure No_Jac (X : Vector; Jx : out Vector; Allowed : out Boolean) is
   begin
      Jx := [others => 0.0];
      Allowed := X'Length > 0;
   end No_Jac;
   function Run is new Solve (F, No_Jac, False);
begin
   return Run (X0, O);
end Solve_System;
