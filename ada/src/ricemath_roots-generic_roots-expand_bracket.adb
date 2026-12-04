separate (Ricemath_Roots.Generic_Roots)
function Expand_Bracket
  (A, B, Factor : Real; Max_Steps : Interfaces.Unsigned_32)
   return Bracket_Outcome
is
   use Ops;
   procedure Begin_Run is new Start (F);
   S      : Bracket_Info;
   Done   : Boolean;
   Result : Root_Outcome;
   Centre : Real;
begin
   if not Is_Finite (Factor) or else Factor <= 1.0 then
      return (Invalid_Input, (Invalid_Input, Bad_Factor));
   end if;
   Begin_Run (A, B, Default_Options, S, Done, Result);
   if Done then
      if Result.Status = Ok then
         return
           (Ok,
            (Result.Root.Root,
             Result.Root.Root,
             Result.Root.Value,
             Result.Root.Value,
             S.Evaluations));
      elsif Result.Status /= No_Sign_Change then
         case Result.Status is
            when Invalid_Input    =>
               return (Invalid_Input, Result.Error);

            when Non_Finite_Value =>
               return (Non_Finite_Value, Result.Error);

            when Iteration_Limit  =>
               return (Iteration_Limit, Result.Error);

            when others           =>
               null;
         end case;
      end if;
   else
      return (Ok, S);
   end if;
   Centre := Midpoint (S.Lo, S.Hi);
   for J in 1 .. Max_Steps loop
      S.Lo := Centre - Factor * (Centre - S.Lo);
      S.Hi := Centre + Factor * (S.Hi - Centre);
      if not Is_Finite (S.Lo) or else not Is_Finite (S.Hi) then
         return (Invalid_Input, (Invalid_Input, Bad_Expansion));
      end if;
      S.F_Lo := F (S.Lo);
      S.Evaluations := S.Evaluations + 1;
      if not Is_Finite (S.F_Lo) then
         return (Non_Finite_Value, (Non_Finite_Value, S.Lo, S.F_Lo));
      end if;
      S.F_Hi := F (S.Hi);
      S.Evaluations := S.Evaluations + 1;
      if not Is_Finite (S.F_Hi) then
         return (Non_Finite_Value, (Non_Finite_Value, S.Hi, S.F_Hi));
      end if;
      if S.F_Lo = 0.0
        or else S.F_Hi = 0.0
        or else Opposite_Signs (S.F_Lo, S.F_Hi)
      then
         return (Ok, S);
      end if;
   end loop;
   return (No_Sign_Change, (No_Sign_Change, S.Lo, S.Hi, S.F_Lo, S.F_Hi));
end Expand_Bracket;
