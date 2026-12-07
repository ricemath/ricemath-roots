separate (Ricemath_Roots.Generic_Roots)
function Expand_Bracket
  (A, B, Factor : Real; Max_Steps : Interfaces.Unsigned_32)
   return Bracket_Outcome
is
   use Ops;
   procedure Begin_Run is new Start (F);
   S      : Bracket_Info;
   Done   : Boolean;
   R      : Root_Outcome;
   Centre : Real;
   Result : Bracket_Outcome;
   Fin    : Boolean := False;
   J      : Interfaces.Unsigned_32 := 0;
begin
   Result := (No_Sign_Change, (No_Sign_Change, 0.0, 0.0, 0.0, 0.0));
   if not Is_Finite (Factor) or else Factor <= 1.0 then
      Result := (Invalid_Input, (Invalid_Input, Bad_Factor));
      Fin := True;
   else
      Begin_Run (A, B, Default_Options, S, Done, R);
      if not Done then
         Result := (Ok, S);
         Fin := True;
      elsif R.Status = Ok then
         Result :=
           (Ok,
            (R.Root.Root,
             R.Root.Root,
             R.Root.Value,
             R.Root.Value,
             S.Evaluations));
         Fin := True;
      elsif R.Status /= No_Sign_Change then
         Result := (Error_Status (R.Status), R.Error);
         Fin := True;
      end if;
   end if;
   if not Fin then
      Centre := Midpoint (S.Lo, S.Hi);
      while not Fin and then J < Max_Steps loop
         J := J + 1;
         S.Lo := Centre - Factor * (Centre - S.Lo);
         S.Hi := Centre + Factor * (S.Hi - Centre);
         if not Is_Finite (S.Lo) or else not Is_Finite (S.Hi) then
            Result := (Invalid_Input, (Invalid_Input, Bad_Expansion));
            Fin := True;
         else
            S.F_Lo := F (S.Lo);
            S.Evaluations := S.Evaluations + 1;
            if not Is_Finite (S.F_Lo) then
               Result := (Non_Finite_Value, (Non_Finite_Value, S.Lo, S.F_Lo));
               Fin := True;
            else
               S.F_Hi := F (S.Hi);
               S.Evaluations := S.Evaluations + 1;
               if not Is_Finite (S.F_Hi) then
                  Result :=
                    (Non_Finite_Value, (Non_Finite_Value, S.Hi, S.F_Hi));
                  Fin := True;
               elsif S.F_Lo = 0.0
                 or else S.F_Hi = 0.0
                 or else Opposite_Signs (S.F_Lo, S.F_Hi)
               then
                  Result := (Ok, S);
                  Fin := True;
               end if;
            end if;
         end if;
      end loop;
      if not Fin then
         Result :=
           (No_Sign_Change, (No_Sign_Change, S.Lo, S.Hi, S.F_Lo, S.F_Hi));
      end if;
   end if;
   return Result;
end Expand_Bracket;
