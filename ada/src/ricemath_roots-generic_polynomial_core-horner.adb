separate (Ricemath_Roots.Generic_Polynomial_Core)
procedure Horner
  (C   : Real_Array;
   Rev : Boolean;
   Z   : Complex;
   P   : out Complex;
   Dp  : out Complex;
   B   : out Real)
is
   N  : constant Natural := C'Length - 1;
   Az : constant Real := Cabs (Z);
   function Coef (I : Natural) return Real
   is (if Rev then C (C'First + N - I) else C (C'First + I));
begin
   P := (Coef (N), 0.0);
   Dp := (0.0, 0.0);
   B := abs Coef (N);
   for I in reverse 0 .. N - 1 loop
      Dp := Add (Mul (Dp, Z), P);
      P := Mul (P, Z);
      P.Re := P.Re + Coef (I);
      B := B * Az + abs Coef (I);
   end loop;
end Horner;
