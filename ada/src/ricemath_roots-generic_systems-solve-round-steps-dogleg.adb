separate (Ricemath_Roots.Generic_Systems.Solve.Round.Steps)
procedure Dogleg (W : in out Workspace; Newton : Boolean; D, Gg, Tt : Real) is
   procedure Segment (W : in out Workspace; D : Real);
   procedure Segment (W : in out Workspace; D : Real) is separate;
   N     : constant Natural := W.N;
   Gnorm : constant Real := Sqrt (Gg);
   Alpha : constant Real := Gg / Tt;
   Len   : constant Real := Alpha * Gnorm;
begin
   if Newton and then Sqrt (Dot (W.Pn, W.Pn, N)) <= D then
      W.P (1 .. N) := W.Pn (1 .. N);
   elsif not Is_Finite (Len) or else Len >= D then
      for I in 1 .. N loop
         W.P (I) := -(D / Gnorm) * W.G (I);
      end loop;
   else
      for I in 1 .. N loop
         W.P (I) := -Alpha * W.G (I);
      end loop;
      if Newton then
         Segment (W, D);
      end if;
   end if;
end Dogleg;
