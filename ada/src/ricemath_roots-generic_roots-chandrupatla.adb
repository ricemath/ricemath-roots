separate (Ricemath_Roots.Generic_Roots)
function Chandrupatla
  (A, B : Real; O : Options := Default_Options) return Root_Outcome
is
   use Ops;
   procedure Begin_Run is new Start (F);
   S                                                  : Bracket_Info;
   Done                                               : Boolean;
   Result                                             : Root_Outcome;
   I                                                  :
     Interfaces.Unsigned_32 := 0;
   Xa, Xb, Xc, Fa, Fb, Fc, Lo, Hi, X, Fx, Next, Value : Real;
   function Next_X return Real;
   function Next_X return Real is
      Scale            : constant Real := Fmax (abs Fa, Fmax (abs Fb, abs Fc));
      Ya               : constant Real := Fa / Scale;
      Yb               : constant Real := Fb / Scale;
      Yc               : constant Real := Fc / Scale;
      Xi               : constant Real := (Xa - Xb) / (Xc - Xb);
      Phi              : constant Real := (Ya - Yb) / (Yc - Yb);
      Margin           : constant Real := (Tolerance (O, X) / (Hi - Lo)) * 0.5;
      T                : Real := 0.5;
      Candidate, Point : Real;
   begin
      if Xi > 0.0
        and then Xi < 1.0
        and then Phi > 1.0 - Sqrt (1.0 - Xi)
        and then Phi < Sqrt (Xi)
      then
         Candidate :=
           Ya
           / (Ya - Yb)
           * (Yc / (Yc - Yb))
           + (Xc - Xa) / (Xb - Xa) * (Ya / (Ya - Yc)) * (Yb / (Yb - Yc));
         if Is_Finite (Candidate)
           and then Candidate > 0.0
           and then Candidate < 1.0
         then
            T := Candidate;
         end if;
      end if;
      T := Fmin (Fmax (T, Margin), 1.0 - Margin);
      Point :=
        (if T = 0.5 then Midpoint (Xa, Xb) else Xa * (1.0 - T) + Xb * T);
      return
        (if Point <= Lo
         then Next_Up (Lo)
         elsif Point >= Hi
         then Next_Down (Hi)
         else Point);
   end Next_X;
begin
   Begin_Run (A, B, O, S, Done, Result);
   Xa := S.Hi;
   Xb := S.Lo;
   Fa := S.F_Hi;
   Fb := S.F_Lo;
   Xc := Xb;
   Fc := Fb;
   while not Done loop
      Lo := Fmin (Xa, Xb);
      Hi := Fmax (Xa, Xb);
      X := (if abs Fa <= abs Fb then Xa else Xb);
      Fx := (if abs Fa <= abs Fb then Fa else Fb);
      Result := (Ok, (X, Fx, Lo, Hi, I, S.Evaluations, Tolerance));
      if Converged (O, Lo, Hi, X) then
         Done := True;
      elsif Next_Up (Lo) = Hi then
         Result.Root.Stop := No_Progress;
         Done := True;
      elsif I = O.Max_Iter then
         Result :=
           (Iteration_Limit, (Iteration_Limit, X, Lo, Hi, I, S.Evaluations));
         Done := True;
      else
         Next := Next_X;
         I := I + 1;
         S.Evaluations := S.Evaluations + 1;
         Value := F (Next);
         if not Is_Finite (Value) then
            Result := (Non_Finite_Value, (Non_Finite_Value, Next, Value));
            Done := True;
         elsif Value = 0.0 then
            Result :=
              (Ok, (Next, Value, Lo, Hi, I, S.Evaluations, Exact_Zero));
            Done := True;
         else
            if Opposite_Signs (Fa, Value) then
               Xc := Xb;
               Fc := Fb;
               Xb := Xa;
               Fb := Fa;
            else
               Xc := Xa;
               Fc := Fa;
            end if;
            Xa := Next;
            Fa := Value;
         end if;
      end if;
   end loop;
   return Result;
end Chandrupatla;
