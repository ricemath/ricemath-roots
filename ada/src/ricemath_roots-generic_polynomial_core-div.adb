separate (Ricemath_Roots.Generic_Polynomial_Core)
function Div (A, D : Complex) return Complex is
   R, Den : Real;
   Result : Complex;
begin
   if abs D.Re >= abs D.Im then
      R := D.Im / D.Re;
      Den := D.Re + D.Im * R;
      Result := ((A.Re + A.Im * R) / Den, (A.Im - A.Re * R) / Den);
   else
      R := D.Re / D.Im;
      Den := D.Re * R + D.Im;
      Result := ((A.Re * R + A.Im) / Den, (A.Im * R - A.Re) / Den);
   end if;
   return Result;
end Div;
