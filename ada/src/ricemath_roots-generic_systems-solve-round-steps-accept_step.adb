separate (Ricemath_Roots.Generic_Systems.Solve.Round.Steps)
procedure Accept_Step (W : in out Workspace) is
   N  : constant Natural := W.N;
   Pp : constant Real := Dot (W.P, W.P, N);
   R  : Real;
begin
   if Pp > 0.0 then
      for I in 1 .. N loop
         R := (W.Fnw (I) - W.Fv (I) - W.T (I)) / Pp;
         for J in 1 .. N loop
            W.Jac ((I - 1) * N + J) := W.Jac ((I - 1) * N + J) + R * W.P (J);
         end loop;
      end loop;
   end if;
   W.X (1 .. N) := W.Xn (1 .. N);
   W.Fv (1 .. N) := W.Fnw (1 .. N);
end Accept_Step;
