separate (Ricemath_Roots.Generic_Roots)
procedure Start
  (A, B   : Real;
   O      : Options;
   State  : out Bracket_Info;
   Done   : out Boolean;
   Result : out Root_Outcome)
is
   use Ops;
   V : constant Validation_Result := Validate (O);
   procedure Evaluate (X : Real; Value : out Real);
   procedure Evaluate (X : Real; Value : out Real) is
   begin
      State.Evaluations := State.Evaluations + 1;
      Value := F (X);
      if not Is_Finite (Value) then
         Result := (Non_Finite_Value, (Non_Finite_Value, X, Value));
      elsif Value = 0.0 then
         Result := (Ok, (X, Value, X, X, 0, State.Evaluations, Exact_Zero));
      else
         Done := False;
      end if;
   end Evaluate;
begin
   State := (0.0, 0.0, 0.0, 0.0, 0);
   Done := True;
   Result := (Invalid_Input, (Invalid_Input, Bad_Bracket));
   if not V.Valid then
      Result := (Invalid_Input, (Invalid_Input, V.Reason));
   elsif Is_Finite (A) and then Is_Finite (B) then
      if A <= B then
         State.Lo := A;
         State.Hi := B;
      else
         State.Lo := B;
         State.Hi := A;
      end if;
      Evaluate (State.Lo, State.F_Lo);
      if not Done then
         Done := True;
         Evaluate (State.Hi, State.F_Hi);
         if not Done and then not Opposite_Signs (State.F_Lo, State.F_Hi) then
            Done := True;
            Result :=
              (No_Sign_Change,
               (No_Sign_Change, State.Lo, State.Hi, State.F_Lo, State.F_Hi));
         end if;
      end if;
   end if;
end Start;
