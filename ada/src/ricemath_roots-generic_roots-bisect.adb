separate (Ricemath_Roots.Generic_Roots)
function Bisect
  (A, B : Real; O : Options := Default_Options) return Root_Outcome
is
   use Ops;
   procedure Begin_Run is new Start (F);
   S            : Bracket_Info;
   Done         : Boolean;
   Result       : Root_Outcome;
   I            : Interfaces.Unsigned_32 := 0;
   X, Fx, M, Fm : Real;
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
      end if;
      if I = O.Max_Iter then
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
      elsif Opposite_Signs (S.F_Lo, Fm) then
         S.Hi := M;
         S.F_Hi := Fm;
      else
         S.Lo := M;
         S.F_Lo := Fm;
      end if;
   end loop;
end Bisect;
