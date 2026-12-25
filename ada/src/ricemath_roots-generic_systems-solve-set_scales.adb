separate (Ricemath_Roots.Generic_Systems.Solve)
procedure Set_Scales (W : in out Workspace; O : System_Options) is
begin
   for J in 1 .. W.N loop
      if O.Has_Scale then
         W.Sc (J) := O.Scale (J);
      elsif W.X (J) = 0.0 then
         W.Sc (J) := 1.0;
      else
         W.Sc (J) := abs W.X (J);
      end if;
   end loop;
end Set_Scales;
