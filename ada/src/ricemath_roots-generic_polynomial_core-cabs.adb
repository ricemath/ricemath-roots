separate (Ricemath_Roots.Generic_Polynomial_Core)
function Cabs (A : Complex) return Real is
   X      : constant Real := abs A.Re;
   Y      : constant Real := abs A.Im;
   Big    : constant Real := Real'Max (X, Y);
   Small  : constant Real := Real'Min (X, Y);
   Result : Real;
begin
   if not Is_Finite (Big) or else Big = 0.0 then
      Result := Big;
   else
      Result := Big * Math.Sqrt (1.0 + (Small / Big) * (Small / Big));
   end if;
   return Result;
end Cabs;
