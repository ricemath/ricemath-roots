separate (Ricemath_Roots.Generic_Roots.Brent)
procedure Choose_Step (Half, Min_Step : Real) is
   Tried : constant Boolean :=
     abs Prev_Step > Min_Step
     and then not Reserve
     and then abs Fa > abs Fb
     and then Hi - Lo <= Interp_Width * 0.5;
   Prop  : constant Real := (if Tried then Proposal else 0.0);
begin
   if Tried
     and then Is_Finite (Prop)
     and then abs Prop
              < Fmin (1.5 * abs Half - Min_Step * 0.5, abs Prev_Step * 0.5)
     and then Prop * Half > 0.0
   then
      Interp_Width := Hi - Lo;
      Prev_Step := Step;
      Step := Prop;
   else
      Interp_Width := Inf;
      Step := Half;
      Prev_Step := Half;
   end if;
end Choose_Step;
