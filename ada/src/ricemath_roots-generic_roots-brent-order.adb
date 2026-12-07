separate (Ricemath_Roots.Generic_Roots.Brent)
procedure Order is
begin
   if not Opposite_Signs (Fb, Fc) then
      Xc := Xa;
      Fc := Fa;
      Step := Xb - Xa;
      Prev_Step := Step;
   end if;
   if abs Fc < abs Fb then
      Xa := Xb;
      Fa := Fb;
      Xb := Xc;
      Fb := Fc;
      Xc := Xa;
      Fc := Fa;
   end if;
   Lo := (if Xb < Xc then Xb else Xc);
   Hi := (if Xb < Xc then Xc else Xb);
end Order;
