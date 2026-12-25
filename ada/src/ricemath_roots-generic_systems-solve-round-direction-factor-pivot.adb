separate (Ricemath_Roots.Generic_Systems.Solve.Round.Direction.Factor)
procedure Pivot (W : in out Workspace; K : Positive; Best_Sq : out Real) is
   N    : constant Natural := W.N;
   Best : Positive := K;
   S    : Real;
begin
   Best_Sq := -1.0;
   for J in K .. N loop
      S := 0.0;
      for I in K .. N loop
         S := S + W.Qr ((I - 1) * N + J) * W.Qr ((I - 1) * N + J);
      end loop;
      if S > Best_Sq then
         Best_Sq := S;
         Best := J;
      end if;
   end loop;
   if Best /= K then
      for I in 1 .. N loop
         declare
            Tmp : constant Real := W.Qr ((I - 1) * N + K);
         begin
            W.Qr ((I - 1) * N + K) := W.Qr ((I - 1) * N + Best);
            W.Qr ((I - 1) * N + Best) := Tmp;
         end;
      end loop;
      declare
         Tmp : constant Positive := W.Perm (K);
      begin
         W.Perm (K) := W.Perm (Best);
         W.Perm (Best) := Tmp;
      end;
   end if;
end Pivot;
