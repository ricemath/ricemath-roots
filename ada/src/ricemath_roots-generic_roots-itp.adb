separate (Ricemath_Roots.Generic_Roots)
function ITP (A, B : Real; O : Options := Default_Options) return Root_Outcome
is
   use Ops;
   procedure Begin_Run is new Start (F);
   S                                             : Bracket_Info;
   Done                                          : Boolean;
   Result                                        : Root_Outcome;
   I                                             : Interfaces.Unsigned_32 := 0;
   Initial_Half, Budget, X, Fx, Candidate, Value : Real;
   K                                             : constant Long_Float := 0.4;
   function Half_Width (Lo, Hi : Real) return Real;
   function Half_Width (Lo, Hi : Real) return Real is
      Width : constant Real := Hi - Lo;
   begin
      return (if Is_Finite (Width) then Width * 0.5 else Hi * 0.5 - Lo * 0.5);
   end Half_Width;
   function Next_X return Real;
   function Next_X return Real is
      M            : constant Real := Midpoint (S.Lo, S.Hi);
      Half         : constant Real := Half_Width (S.Lo, S.Hi);
      Scale        : constant Real := Fmax (abs S.F_Lo, abs S.F_Hi);
      Left         : constant Real := abs S.F_Lo / Scale;
      Right        : constant Real := abs S.F_Hi / Scale;
      Fraction     : constant Real := Left / (Left + Right);
      Interpolated : constant Real :=
        S.Lo * (1.0 - Fraction) + S.Hi * Fraction;
      Delta_X      : constant Real := Real (K) * (Half / Initial_Half) * Half;
      Offset       : constant Real := M - Interpolated;
      Truncated    : constant Real :=
        Interpolated + Copy_Sign (Fmin (Delta_X, abs Offset), Offset);
      Radius       : constant Real := Fmax (Budget - Half, 0.0);
      Shift        : constant Real := Truncated - M;
      Point        : constant Real :=
        M + Copy_Sign (Fmin (abs Shift, Radius), Shift);
   begin
      return Fmin (Fmax (Point, Next_Up (S.Lo)), Next_Down (S.Hi));
   end Next_X;
begin
   Begin_Run (A, B, O, S, Done, Result);
   if Done then
      return Result;
   end if;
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
   loop
      X := (if abs S.F_Lo <= abs S.F_Hi then S.Lo else S.Hi);
      Fx := (if abs S.F_Lo <= abs S.F_Hi then S.F_Lo else S.F_Hi);
      Result := (Ok, (X, Fx, S.Lo, S.Hi, I, S.Evaluations, Tolerance));
      if Converged (O, S.Lo, S.Hi, X) then
         return Result;
      elsif Next_Up (S.Lo) >= S.Hi then
         Result.Root.Stop := No_Progress;
         return Result;
      elsif I = O.Max_Iter then
         return
           (Iteration_Limit,
            (Iteration_Limit, X, S.Lo, S.Hi, I, S.Evaluations));
      end if;
      Candidate := Next_X;
      I := I + 1;
      S.Evaluations := S.Evaluations + 1;
      Value := F (Candidate);
      if not Is_Finite (Value) then
         return (Non_Finite_Value, (Non_Finite_Value, Candidate, Value));
      elsif Value = 0.0 then
         return
           (Ok, (Candidate, Value, S.Lo, S.Hi, I, S.Evaluations, Exact_Zero));
      elsif Opposite_Signs (S.F_Lo, Value) then
         S.Hi := Candidate;
         S.F_Hi := Value;
      else
         S.Lo := Candidate;
         S.F_Lo := Value;
      end if;
      Budget := Budget * 0.5;
   end loop;
end ITP;
