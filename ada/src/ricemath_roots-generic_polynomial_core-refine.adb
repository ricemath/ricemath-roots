separate (Ricemath_Roots.Generic_Polynomial_Core)
function Refine (C : Real_Array; Z0 : Complex) return Complex is
   Z, Nxt, Ratio, Pn, Pz, Dp : Complex;
   Ok                        : Boolean;
   B                         : Real;
begin
   Z := Z0;
   for Step in 1 .. 2 loop
      Newton_Ratio (C, Z, Ratio, Ok);
      Nxt := Sub (Z, Ratio);
      Horner (C, False, Nxt, Pn, Dp, B);
      Horner (C, False, Z, Pz, Dp, B);
      if Is_Finite (Nxt.Re)
        and then Is_Finite (Nxt.Im)
        and then Cabs (Pn) <= Cabs (Pz)
      then
         Z := Nxt;
      end if;
   end loop;
   return Z;
end Refine;
