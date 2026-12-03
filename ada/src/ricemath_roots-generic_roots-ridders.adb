separate (Ricemath_Roots.Generic_Roots)
function Ridders
  (A, B : Real; O : Options := Default_Options) return Root_Outcome
is
   use Ops;
   procedure Begin_Run is new Start (F);
   S                                    : Bracket_Info;
   Done                                 : Boolean;
   Result                               : Root_Outcome;
   I                                    : Interfaces.Unsigned_32 := 0;
   X, Fx, M, Fm, Candidate, Denominator : Real;
   procedure Fit;
   procedure Fit is
      Scale     : constant Real :=
        Fmax (abs Fm, Fmax (abs S.F_Lo, abs S.F_Hi));
      U         : constant Real := Fm / Scale;
      V         : constant Real := S.F_Lo / Scale;
      W         : constant Real := S.F_Hi / Scale;
      Direction : constant Real := (if S.F_Lo > S.F_Hi then 1.0 else -1.0);
   begin
      Denominator := Sqrt (U * U - V * W);
      Candidate := M + (M - S.Lo) * (Direction * (U / Denominator));
   end Fit;
   procedure Retain (Point, Value : Real);
   procedure Retain (Point, Value : Real) is
   begin
      if Opposite_Signs (S.F_Lo, Value) then
         S.Hi := Point;
         S.F_Hi := Value;
      else
         S.Lo := Point;
         S.F_Lo := Value;
      end if;
   end Retain;
begin
   Begin_Run (A, B, O, S, Done, Result);
   if Done then
      return Result;
   end if;
   loop
      X := S.Lo;
      Fx := S.F_Lo;
      if abs S.F_Lo > abs S.F_Hi then
         X := S.Hi;
         Fx := S.F_Hi;
      end if;
      Result := (Ok, (X, Fx, S.Lo, S.Hi, I, S.Evaluations, Tolerance));
      if Converged (O, S.Lo, S.Hi, X) then
         return Result;
      end if;
      M := Midpoint (S.Lo, S.Hi);
      if not (S.Lo < M and then M < S.Hi) then
         Result.Root.Stop := No_Progress;
         return Result;
      elsif I = O.Max_Iter then
         return
           (Iteration_Limit,
            (Iteration_Limit, X, S.Lo, S.Hi, I, S.Evaluations));
      end if;
      I := I + 1;
      S.Evaluations := S.Evaluations + 1;
      Fm := F (M);
      if not Is_Finite (Fm) then
         return (Non_Finite_Value, (Non_Finite_Value, M, Fm));
      elsif Fm = 0.0 then
         return (Ok, (M, Fm, S.Lo, S.Hi, I, S.Evaluations, Exact_Zero));
      end if;
      Fit;
      Retain (M, Fm);
      if Denominator /= 0.0 and then S.Lo < Candidate and then Candidate < S.Hi
      then
         S.Evaluations := S.Evaluations + 1;
         Fx := F (Candidate);
         if not Is_Finite (Fx) then
            return (Non_Finite_Value, (Non_Finite_Value, Candidate, Fx));
         elsif Fx = 0.0 then
            return
              (Ok, (Candidate, Fx, S.Lo, S.Hi, I, S.Evaluations, Exact_Zero));
         end if;
         Retain (Candidate, Fx);
      end if;
   end loop;
end Ridders;
