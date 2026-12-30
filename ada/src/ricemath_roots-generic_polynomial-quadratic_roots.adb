separate (Ricemath_Roots.Generic_Polynomial)
function Quadratic_Roots (A, B, C : Real) return Outcome is
   M                                                      : constant Real :=
     Real'Max (Real'Max (abs A, abs B), abs C);
   E                                                      : Integer;
   An, Bn, Cn, Four_A, P, Dp, W, Dw, D, Q, X1, X2, Re, Im : Real;
   Result                                                 : Outcome;
begin
   if not (Is_Finite (A) and then Is_Finite (B) and then Is_Finite (C)) then
      Result := Fail (Bad_Coefficients);
   elsif A = 0.0 then
      Result := Fail (Zero_Leading);
   else
      E := Real'Exponent (M);
      An := Real'Scaling (A, -E);
      Bn := Real'Scaling (B, -E);
      Cn := Real'Scaling (C, -E);
      if An = 0.0 then
         Result := Fail (Small_Leading);
      else
         Four_A := 4.0 * An;
         P := Bn * Bn;
         Dp := Product_Error (Bn, Bn, P);
         W := Four_A * Cn;
         Dw := Product_Error (Four_A, Cn, W);
         D := (P - W) + (Dp - Dw);
         if D < 0.0 then
            Re := -Bn / (2.0 * An);
            Im := Math.Sqrt (-D) / (2.0 * abs An);
            Result := (Ok, (2, [Re, Re, 0.0], [Im, -Im, 0.0]), 0);
         else
            Q := -(Bn + Real'Copy_Sign (Math.Sqrt (D), Bn)) * 0.5;
            X1 := 0.0;
            X2 := 0.0;
            if Q /= 0.0 then
               X1 := Q / An;
               X2 := Cn / Q;
            end if;
            Result :=
              (Ok,
               (2,
                [Real'Min (X1, X2), Real'Max (X1, X2), 0.0],
                [others => 0.0]),
               0);
         end if;
      end if;
   end if;
   return Result;
end Quadratic_Roots;
