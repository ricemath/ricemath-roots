separate (Ricemath_Roots.Generic_Polynomial)
function Cubic_Roots (A, B, C, D : Real) return Outcome is
   Bn        : constant Real := B / A;
   Cn        : constant Real := C / A;
   Dn        : constant Real := D / A;
   Radius    : Real;
   function F (X : Real) return Real
   is (((X + Bn) * X + Cn) * X + Dn);
   function Solve is new Solver.Brent (F);
   O         : Options := Solver.Default_Options;
   Found     : Solver.Root_Outcome;
   R, Q1, Q0 : Real;
   Quad      : Outcome;
   Z         : Complex;
   Result    : Outcome;
begin
   if not (Is_Finite (A)
           and then Is_Finite (B)
           and then Is_Finite (C)
           and then Is_Finite (D))
   then
      Result := Fail (Bad_Coefficients);
   elsif A = 0.0 then
      Result := Fail (Zero_Leading);
   else
      Radius := 1.0 + Real'Max (Real'Max (abs Bn, abs Cn), abs Dn);
      if not Is_Finite (Radius) then
         Result := Fail (Large_Coefficients);
      else
         O.Xtol := 0.0;
         O.Max_Iter := 400;
         Found := Solve (-Radius, Radius, O);
         if Found.Status /= Ok then
            Result := Fail (Found.Error);
         else
            R := Polish (Found.Root.Root, Bn, Cn, Dn);
            Q1 := Bn + R;
            Q0 := Cn + R * Q1;
            if R /= 0.0 and then abs (R * Q1) > abs Cn then
               Q0 := -Dn / R;
            end if;
            Quad := Quadratic_Roots (1.0, Q1, Q0);
            if Quad.Status /= Ok then
               Result := Quad;
            else
               Result :=
                 (Ok,
                  (3,
                   [R, Quad.Small.Re (0), Quad.Small.Re (1)],
                   [0.0, Quad.Small.Im (0), Quad.Small.Im (1)]),
                  0);
               if Result.Small.Im (1) /= 0.0 then
                  --  A complex pair: refine one root against the whole cubic.
                  Z :=
                    Refine
                      ([Dn, Cn, Bn, 1.0],
                       (Result.Small.Re (1), Result.Small.Im (1)));
                  Result.Small.Re := [R, Z.Re, Z.Re];
                  Result.Small.Im := [0.0, Z.Im, -Z.Im];
               end if;
            end if;
         end if;
      end if;
   end if;
   return Result;
end Cubic_Roots;
