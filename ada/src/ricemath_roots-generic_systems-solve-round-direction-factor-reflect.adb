separate (Ricemath_Roots.Generic_Systems.Solve.Round.Direction.Factor)
procedure Reflect (W : in out Workspace; K : Positive) is
   N : constant Natural := W.N;
   S : Real;
begin
   for J in K + 1 .. N loop
      S := 0.0;
      for I in K .. N loop
         S := S + W.Qr ((I - 1) * N + K) * W.Qr ((I - 1) * N + J);
      end loop;
      S := S * W.Beta (K);
      for I in K .. N loop
         W.Qr ((I - 1) * N + J) :=
           W.Qr ((I - 1) * N + J) - S * W.Qr ((I - 1) * N + K);
      end loop;
   end loop;
end Reflect;
