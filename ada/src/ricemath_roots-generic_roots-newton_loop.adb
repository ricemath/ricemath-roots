separate (Ricemath_Roots.Generic_Roots)
function Newton_Loop (A, B, X0 : Real; O : Options) return Root_Outcome is
   use Ops;
   D1, D2                                                      : Real;
   function Value (X : Real) return Real;
   function Value (X : Real) return Real is
      V : Real;
   begin
      F (X, V, D1, D2);
      return V;
   end Value;
   procedure Begin_Run is new Start (Value);
   S                                                           : Bracket_Info;
   Done                                                        : Boolean;
   Result                                                      : Root_Outcome;
   I                                                           :
     Interfaces.Unsigned_32 := 0;
   Candidate                                                   : Real := X0;
   Previous, Two_Ago, Width, Best, Fb, M, Fx, Step, Correction : Real;
begin
   if not Is_Finite (X0) or else X0 < Fmin (A, B) or else X0 > Fmax (A, B) then
      return (Invalid_Input, (Invalid_Input, Bad_Start));
   end if;
   Begin_Run (A, B, O, S, Done, Result);
   if Done then
      return Result;
   end if;
   Previous := S.Hi * 0.5 - S.Lo * 0.5;
   Two_Ago := Previous;
   loop
      Best := S.Lo;
      Fb := S.F_Lo;
      if abs Fb > abs S.F_Hi then
         Best := S.Hi;
         Fb := S.F_Hi;
      end if;
      Result := (Ok, (Best, Fb, S.Lo, S.Hi, I, S.Evaluations, Tolerance));
      if Converged (O, S.Lo, S.Hi, Best) then
         return Result;
      end if;
      M := Midpoint (S.Lo, S.Hi);
      if not (S.Lo < M and then M < S.Hi) then
         Result.Root.Stop := No_Progress;
         return Result;
      end if;
      if I = O.Max_Iter then
         return
           (Iteration_Limit,
            (Iteration_Limit, Best, S.Lo, S.Hi, I, S.Evaluations));
      end if;
      Width := S.Hi * 0.5 - S.Lo * 0.5;
      if not Is_Finite (Candidate)
        or else (I > 0
                 and then not (S.Lo < Candidate and then Candidate < S.Hi))
        or else (I >= 2 and then Width > Two_Ago * 0.5)
      then
         Candidate := M;
      end if;
      I := I + 1;
      S.Evaluations := S.Evaluations + 1;
      Fx := Value (Candidate);
      if not Is_Finite (Fx) then
         return (Non_Finite_Value, (Non_Finite_Value, Candidate, Fx));
      elsif Fx = 0.0 then
         return
           (Ok, (Candidate, Fx, S.Lo, S.Hi, I, S.Evaluations, Exact_Zero));
      elsif Opposite_Signs (S.F_Lo, Fx) then
         S.Hi := Candidate;
         S.F_Hi := Fx;
      else
         S.Lo := Candidate;
         S.F_Lo := Fx;
      end if;
      if D1 = 0.0 or else not Is_Finite (D1) or else not Is_Finite (D2) then
         Candidate := Midpoint (S.Lo, S.Hi);
      else
         Step := Fx / D1;
         Correction := 1.0 - (Step * 0.5) * (D2 / D1);
         Candidate := Candidate - Step / Correction;
      end if;
      Two_Ago := Previous;
      Previous := Width;
   end loop;
end Newton_Loop;
