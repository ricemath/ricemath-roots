separate (Ricemath_Roots.Generic_Polynomial_Core)
function Hull_Index (T : Real; Limit : Natural) return Natural is
   Result : Natural := Limit;
begin
   for I in reverse 0 .. Limit loop
      if Real (I) >= T then
         Result := I;
      end if;
   end loop;
   return Result;
end Hull_Index;
