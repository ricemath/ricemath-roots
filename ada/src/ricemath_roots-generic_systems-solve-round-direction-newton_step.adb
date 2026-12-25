separate (Ricemath_Roots.Generic_Systems.Solve.Round.Direction)
procedure Newton_Step (W : in out Workspace) is
   N : constant Natural := W.N;
   S : Real;
begin
   for I in 1 .. N loop
      W.T (I) := -W.Fv (I);
   end loop;
   for K in 1 .. N loop
      S := 0.0;
      for I in K .. N loop
         S := S + W.Qr ((I - 1) * N + K) * W.T (I);
      end loop;
      S := S * W.Beta (K);
      for I in K .. N loop
         W.T (I) := W.T (I) - S * W.Qr ((I - 1) * N + K);
      end loop;
   end loop;
   for K in reverse 1 .. N loop
      S := W.T (K);
      for J in K + 1 .. N loop
         S := S - W.Qr ((K - 1) * N + J) * W.T (J);
      end loop;
      W.T (K) := S / W.Rd (K);
   end loop;
   for K in 1 .. N loop
      W.Pn (W.Perm (K)) := W.T (K);
   end loop;
end Newton_Step;
