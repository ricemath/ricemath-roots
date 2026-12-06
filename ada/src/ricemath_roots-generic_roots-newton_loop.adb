separate (Ricemath_Roots.Generic_Roots)
function Newton_Loop (A, B, X0 : Real; O : Options) return Root_Outcome is
   use Ops;
   D1, D2                                     : Real;
   function Value (X : Real) return Real;
   function Value (X : Real) return Real is
      V : Real;
   begin
      F (X, V, D1, D2);
      return V;
   end Value;
   procedure Begin_Run is new Start (Value);
   S                                          : Bracket_Info;
   Done                                       : Boolean;
   R                                          : Root_Outcome;
   I                                          : Interfaces.Unsigned_32 := 0;
   X                                          : Real := X0;
   Prev, Old, Width, Best, Fb, M, Fx, Step, C : Real;
begin
   if not Is_Finite (X0) or else X0 < Fmin (A, B) or else X0 > Fmax (A, B) then
      return (Invalid_Input, (Invalid_Input, Bad_Start));
   end if;
   Begin_Run (A, B, O, S, Done, R);
   if Done then
      return R;
   end if;
   Prev := S.Hi * 0.5 - S.Lo * 0.5;
   Old := Prev;
   loop
      Best := (if abs S.F_Lo <= abs S.F_Hi then S.Lo else S.Hi);
      Fb := (if Best = S.Lo then S.F_Lo else S.F_Hi);
      R := (Ok, (Best, Fb, S.Lo, S.Hi, I, S.Evaluations, Tolerance));
      if Converged (O, S.Lo, S.Hi, Best) then
         return R;
      end if;
      M := Midpoint (S.Lo, S.Hi);
      if not (S.Lo < M and then M < S.Hi) then
         R.Root.Stop := No_Progress;
         return R;
      end if;
      if I = O.Max_Iter then
         return
           (Iteration_Limit,
            (Iteration_Limit, Best, S.Lo, S.Hi, I, S.Evaluations));
      end if;
      Width := S.Hi * 0.5 - S.Lo * 0.5;
      if not Is_Finite (X)
        or else (I > 0 and then not (S.Lo < X and then X < S.Hi))
        or else (I >= 2 and then Width > Old * 0.5)
      then
         X := M;
      end if;
      I := I + 1;
      S.Evaluations := S.Evaluations + 1;
      Fx := Value (X);
      if not Is_Finite (Fx) then
         return (Non_Finite_Value, (Non_Finite_Value, X, Fx));
      elsif Fx = 0.0 then
         return (Ok, (X, Fx, S.Lo, S.Hi, I, S.Evaluations, Exact_Zero));
      elsif Opposite_Signs (S.F_Lo, Fx) then
         S.Hi := X;
         S.F_Hi := Fx;
      else
         S.Lo := X;
         S.F_Lo := Fx;
      end if;
      if D1 = 0.0 or else not Is_Finite (D1) or else not Is_Finite (D2) then
         X := Midpoint (S.Lo, S.Hi);
      else
         Step := Fx / D1;
         C := 1.0 - (Step * 0.5) * (D2 / D1);
         X := X - Step / C;
      end if;
      Old := Prev;
      Prev := Width;
   end loop;
end Newton_Loop;
