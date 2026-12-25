separate (Ricemath_Roots.Generic_Systems.Solve.Round.Steps.Dogleg)
procedure Segment (W : in out Workspace; D : Real) is
   N                  : constant Natural := W.N;
   A, B, C, Disc, Tau : Real;
begin
   for I in 1 .. N loop
      W.T (I) := W.Pn (I) - W.P (I);
   end loop;
   A := Dot (W.T, W.T, N);
   B := Dot (W.P, W.T, N);
   C := Dot (W.P, W.P, N) - D * D;
   Disc := Sqrt (Rmax (B * B - A * C, 0.0));
   Tau := (if B > 0.0 then -C / (B + Disc) else (Disc - B) / A);
   Tau := Rmin (Rmax (Tau, 0.0), 1.0);
   for I in 1 .. N loop
      W.P (I) := W.P (I) + Tau * W.T (I);
   end loop;
end Segment;
