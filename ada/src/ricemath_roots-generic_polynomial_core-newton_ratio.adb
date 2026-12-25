separate (Ricemath_Roots.Generic_Polynomial_Core)
procedure Newton_Ratio
  (C : Real_Array; Z : Complex; Ratio : out Complex; Ok : out Boolean)
is
   N             : constant Natural := C'Length - 1;
   Nt            : constant Real := Real (N);
   Tol           : constant Real := 4.0 * Nt * Real'Model_Epsilon;
   P, Dp, W, Den : Complex;
   B             : Real;
begin
   if Cabs (Z) <= 1.0 then
      Horner (C, False, Z, P, Dp, B);
      if (P.Re = 0.0 and then P.Im = 0.0) then
         Ratio := (0.0, 0.0);
         Ok := True;
      else
         Ratio := Div (P, Dp);
         Ok := Cabs (P) <= Tol * B;
      end if;
   else
      W := Div ((1.0, 0.0), Z);
      Horner (C, True, W, P, Dp, B);
      if (P.Re = 0.0 and then P.Im = 0.0) then
         Ratio := (0.0, 0.0);
         Ok := True;
      else
         Den := Sub (Mul ((Nt, 0.0), P), Mul (W, Dp));
         Ratio := Div (Mul (Z, P), Den);
         Ok := Cabs (P) <= Tol * B;
      end if;
   end if;
end Newton_Ratio;
