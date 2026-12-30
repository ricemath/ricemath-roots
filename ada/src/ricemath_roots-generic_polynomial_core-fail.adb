separate (Ricemath_Roots.Generic_Polynomial_Core)
function Fail (E : Error_Info) return Outcome is
   Result : Outcome (E.Status);
begin
   Result.Error := E;
   return Result;
end Fail;
