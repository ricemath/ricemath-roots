separate (Ricemath_Roots.Generic_Polynomial_Core)
function Valid_Polynomial (C : Real_Array) return Boolean is
   Result : Boolean := C (C'Last) /= 0.0;
begin
   for X of C loop
      Result := Result and then Is_Finite (X);
   end loop;
   return Result;
end Valid_Polynomial;
