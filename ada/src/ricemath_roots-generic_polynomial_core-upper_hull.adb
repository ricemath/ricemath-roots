separate (Ricemath_Roots.Generic_Polynomial_Core)
function Upper_Hull
  (C : Real_Array; Lnv, Hull : in out Real_Array) return Natural
is
   Count                  : Natural := 0;
   I0, I1                 : Natural;
   X0, Y0, X1, Y1, X2, Y2 : Real;
begin
   for I in 0 .. C'Length - 1 loop
      if C (C'First + I) /= 0.0 then
         Lnv (Lnv'First + I) := Math.Log (abs C (C'First + I));
         while Count >= 2 loop
            I0 := Hull_Index (Hull (Hull'First + Count - 2), C'Length);
            I1 := Hull_Index (Hull (Hull'First + Count - 1), C'Length);
            X0 := Real (I0);
            Y0 := Lnv (Lnv'First + I0);
            X1 := Real (I1);
            Y1 := Lnv (Lnv'First + I1);
            X2 := Real (I);
            Y2 := Lnv (Lnv'First + I);
            exit when (X1 - X0) * (Y2 - Y0) - (Y1 - Y0) * (X2 - X0) < 0.0;
            Count := Count - 1;
         end loop;
         Hull (Hull'First + Count) := Real (I);
         Count := Count + 1;
      end if;
   end loop;
   return Count;
end Upper_Hull;
