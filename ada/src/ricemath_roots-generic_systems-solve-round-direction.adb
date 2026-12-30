separate (Ricemath_Roots.Generic_Systems.Solve.Round)
procedure Direction
  (W        : in out Workspace;
   Singular : out Boolean;
   Cond     : out Real;
   Gg       : out Real;
   Tt       : out Real)
is
   procedure Factor
     (W : in out Workspace; Singular : out Boolean; Cond : out Real);
   procedure Factor
     (W : in out Workspace; Singular : out Boolean; Cond : out Real)
   is separate;
   procedure Newton_Step (W : in out Workspace);
   procedure Newton_Step (W : in out Workspace) is separate;
   N : constant Natural := W.N;
   S : Real;
begin
   Factor (W, Singular, Cond);
   if not Singular then
      Newton_Step (W);
   end if;
   for J in 1 .. N loop
      S := 0.0;
      for I in 1 .. N loop
         S := S + W.Jac ((I - 1) * N + J) * W.Fv (I);
      end loop;
      W.G (J) := S;
   end loop;
   for I in 1 .. N loop
      S := 0.0;
      for J in 1 .. N loop
         S := S + W.Jac ((I - 1) * N + J) * W.G (J);
      end loop;
      W.Jp (I) := S;
   end loop;
   Gg := Dot (W.G, W.G, N);
   Tt := Dot (W.Jp, W.Jp, N);
end Direction;
