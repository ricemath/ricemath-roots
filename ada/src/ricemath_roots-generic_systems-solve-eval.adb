separate (Ricemath_Roots.Generic_Systems.Solve)
procedure Eval
  (W    : in out Workspace;
   Pt   : Vector;
   Res  : out Vector;
   Kind : out Eval_Kind)
is
   Allowed : Boolean;
begin
   W.Evals := W.Evals + 1;
   F (Pt, Res, Allowed);
   Kind := Good;
   if not Allowed then
      Kind := Refused;
   else
      for I in Res'Range loop
         if Kind = Good and then not Is_Finite (Res (I)) then
            Kind := Not_Finite;
            W.Bad_X := Pt (Pt'First + I - Res'First);
            W.Bad_Value := Res (I);
         end if;
      end loop;
   end if;
end Eval;
