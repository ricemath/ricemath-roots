separate (Ricemath_Roots.Generic_Polynomial_Core)
function Product_Error (A, B, P : Real) return Real is
   Split_Factor : constant Real :=
     Real'Scaling (1.0, (Real'Machine_Mantissa + 1) / 2) + 1.0;
   Ca           : constant Real := Split_Factor * A;
   Ah           : constant Real := Ca - (Ca - A);
   Al           : constant Real := A - Ah;
   Cb           : constant Real := Split_Factor * B;
   Bh           : constant Real := Cb - (Cb - B);
   Bl           : constant Real := B - Bh;
begin
   return ((Ah * Bh - P) + Ah * Bl + Al * Bh) + Al * Bl;
end Product_Error;
