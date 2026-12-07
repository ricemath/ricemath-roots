separate (Ricemath_Roots.Generic_Roots)
function ITP (A, B : Real; O : Options := Default_Options) return Root_Outcome
is
   use Ops;
   procedure Begin_Run is new Start (F);
   S                                     : Bracket_Info;
   N                                     : Interfaces.Unsigned_32 renames
     S.Evaluations;
   Done                                  : Boolean;
   Result                                : Root_Outcome;
   I                                     : Interfaces.Unsigned_32 := 0;
   Initial_Half, Budget, X, Fx, C, Value : Real;
   K                                     : constant Long_Float := 0.4;
   function Half_Width (Lo, Hi : Real) return Real
   is (if Is_Finite (Hi - Lo) then (Hi - Lo) * 0.5 else Hi * 0.5 - Lo * 0.5);
   function Next_X return Real;
   function Next_X return Real is
      M       : constant Real := Midpoint (S.Lo, S.Hi);
      Half    : constant Real := Half_Width (S.Lo, S.Hi);
      Scale   : constant Real := Fmax (abs S.F_Lo, abs S.F_Hi);
      Left    : constant Real := abs S.F_Lo / Scale;
      T       : constant Real := Left / (Left + abs S.F_Hi / Scale);
      Delta_X : constant Real := Real (K) * (Half / Initial_Half) * Half;
      P       : Real := S.Lo * (1.0 - T) + S.Hi * T;
   begin
      P := P + Copy_Sign (Fmin (Delta_X, abs (M - P)), M - P);
      P :=
        M + Copy_Sign (Fmin (abs (P - M), Fmax (Budget - Half, 0.0)), P - M);
      return Fmin (Fmax (P, Next_Up (S.Lo)), Next_Down (S.Hi));
   end Next_X;
begin
   Begin_Run (A, B, O, S, Done, Result);
   if not Done then
      Initial_Half := Half_Width (S.Lo, S.Hi);
      Budget :=
        Fmax
          ((if O.Xtol > 0.0
            then O.Xtol * 0.5
            else Epsilon * Fmax (abs S.Lo, abs S.Hi) * 0.5),
           Next_Up (0.0));
      while Budget < Initial_Half loop
         Budget := Fmin (Budget * 2.0, Max_Value);
      end loop;
      Budget := Fmin (Budget * 2.0, Max_Value);
   end if;
   while not Done loop
      X := (if abs S.F_Lo <= abs S.F_Hi then S.Lo else S.Hi);
      Fx := (if abs S.F_Lo <= abs S.F_Hi then S.F_Lo else S.F_Hi);
      Result := (Ok, (X, Fx, S.Lo, S.Hi, I, N, Tolerance));
      if Converged (O, S.Lo, S.Hi, X) then
         Done := True;
      elsif Next_Up (S.Lo) >= S.Hi then
         Result.Root.Stop := No_Progress;
         Done := True;
      elsif I = O.Max_Iter then
         Result := (Iteration_Limit, (Iteration_Limit, X, S.Lo, S.Hi, I, N));
         Done := True;
      else
         C := Next_X;
         I := I + 1;
         N := N + 1;
         Value := F (C);
         if not Is_Finite (Value) then
            Result := (Non_Finite_Value, (Non_Finite_Value, C, Value));
            Done := True;
         elsif Value = 0.0 then
            Result := (Ok, (C, Value, S.Lo, S.Hi, I, N, Exact_Zero));
            Done := True;
         else
            if Opposite_Signs (S.F_Lo, Value) then
               S := (S.Lo, C, S.F_Lo, Value, N);
            else
               S := (C, S.Hi, Value, S.F_Hi, N);
            end if;
            Budget := Budget * 0.5;
         end if;
      end if;
   end loop;
   return Result;
end ITP;
