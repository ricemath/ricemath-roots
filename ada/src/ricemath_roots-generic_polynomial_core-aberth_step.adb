separate (Ricemath_Roots.Generic_Polynomial_Core)
procedure Aberth_Step (Z : in out Complex_Array; K : Natural; Nk : Complex) is
   One  : constant Complex := (1.0, 0.0);
   Zk   : constant Complex := Z (K);
   S    : Complex := (0.0, 0.0);
   W    : Complex;
   Step : Real;
begin
   for J in Z'Range loop
      if J /= K then
         S := Add (S, Div (One, Sub (Zk, Z (J))));
      end if;
   end loop;
   W := Div (Nk, Sub (One, Mul (Nk, S)));
   if Is_Finite (W.Re) and then Is_Finite (W.Im) then
      Z (K) := Sub (Zk, W);
   else
      --  Not finite (a repeated point, or p' = 0): move a fixed step.
      Step := Math.Sqrt (Real'Model_Epsilon) * (Cabs (Zk) + 1.0);
      Z (K) := Add (Zk, (0.6 * Step, 0.8 * Step));
   end if;
end Aberth_Step;
