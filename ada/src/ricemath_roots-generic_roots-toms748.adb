separate (Ricemath_Roots.Generic_Roots)
function TOMS748
  (A, B : Real; O : Options := Default_Options) return Root_Outcome
is
   use Ops;
   procedure Begin_Run is new Start (F);
   type Point is record
      X, Y : Real;
   end record;
   type Points is array (Natural range 0 .. 3) of Point;
   S                  : Bracket_Info;
   Done               : Boolean;
   Result             : Root_Outcome;
   Lo, Hi, D, E, Best : Point;
   History            : Natural range 0 .. 2 := 0;
   I                  : Interfaces.Unsigned_32 := 0;
   Phase              : Natural range 0 .. 4 := 0;
   Old_Half, X, Fx    : Real;
   function Secant (Left, Right : Point) return Real;
   function Inverse_Cubic (P : Points) return Real;
   function Quadratic (Steps : Positive) return Real;
   function Next_X return Real;
   procedure Prepare;
   procedure Retain;
   function Inverse_Cubic (P : Points) return Real is
      type Values is array (Natural range 0 .. 3) of Real;
      Abscissae, Y : Values;
      Scale        : Real := 0.0;
      Difference   : Real;
   begin
      for V of P loop
         Scale := Fmax (Scale, abs V.Y);
      end loop;
      for J in P'Range loop
         Abscissae (J) := P (J).X;
         Y (J) := P (J).Y / Scale;
      end loop;
      for Order in 1 .. 3 loop
         for J in 0 .. 3 - Order loop
            Difference := Y (J + Order) - Y (J);
            if abs Difference
              <= 32.0 * Epsilon * Fmax (abs Y (J), abs Y (J + Order))
            then
               return Real'Invalid_Value;
            end if;
            Abscissae (J) :=
              Abscissae (J)
              + (Abscissae (J) - Abscissae (J + 1)) * (Y (J) / Difference);
         end loop;
      end loop;
      return Abscissae (0);
   end Inverse_Cubic;
   function Next_X return Real is
      M         : constant Real := Midpoint (Lo.X, Hi.X);
      Half      : constant Real := Hi.X * 0.5 - Lo.X * 0.5;
      Margin    : constant Real :=
        Fmin (Tolerance (O, Best.X) * 0.5, Half * 0.5);
      Candidate : Real := M;
      Step      : Real;
   begin
      case Phase is
         when 0     =>
            Candidate := Secant (Lo, Hi);

         when 1 | 2 =>
            Candidate := Real'Invalid_Value;
            if History = 2 then
               Candidate := Inverse_Cubic ([Lo, Hi, D, E]);
            end if;
            if not (Lo.X < Candidate and then Candidate < Hi.X) then
               Candidate :=
                 (if History > 0
                  then Quadratic (Phase + 1)
                  else Secant (Lo, Hi));
            end if;

         when 3     =>
            Step := 2.0 * (Secant (Lo, Hi) - Best.X);
            if abs Step <= Half and then abs Step >= Half * 0.5 then
               Candidate := Best.X + Step;
            end if;

         when 4     =>
            null;
      end case;
      if not Is_Finite (Candidate)
        or else Candidate < Lo.X
        or else Candidate > Hi.X
      then
         Candidate := M;
      end if;
      return
        Fmin
          (Fmax (Candidate, Fmax (Lo.X + Margin, Next_Up (Lo.X))),
           Fmin (Hi.X - Margin, Next_Down (Hi.X)));
   end Next_X;
   procedure Prepare is
   begin
      Best := (if abs Lo.Y <= abs Hi.Y then Lo else Hi);
      Result :=
        (Ok, (Best.X, Best.Y, Lo.X, Hi.X, I, S.Evaluations, Tolerance));
      Done := True;
      if Converged (O, Lo.X, Hi.X, Best.X) then
         return;
      elsif Next_Up (Lo.X) >= Hi.X then
         Result.Root.Stop := No_Progress;
         return;
      end if;
      if Phase = 4 and then Hi.X - Lo.X <= Old_Half then
         Phase := 1;
      end if;
      if Phase <= 1 then
         if I = O.Max_Iter then
            Result :=
              (Iteration_Limit,
               (Iteration_Limit, Best.X, Lo.X, Hi.X, I, S.Evaluations));
            return;
         end if;
         I := I + 1;
         Old_Half := Hi.X * 0.5 - Lo.X * 0.5;
      end if;
      Done := False;
   end Prepare;
   function Quadratic (Steps : Positive) return Real is
      Scale             : constant Real :=
        Fmax (abs Lo.Y, Fmax (abs Hi.Y, abs D.Y));
      Fa                : constant Real := Lo.Y / Scale;
      Fb                : constant Real := Hi.Y / Scale;
      Fd                : constant Real := D.Y / Scale;
      Td                : constant Real := (D.X - Lo.X) / (Hi.X - Lo.X);
      Slope             : constant Real := Fb - Fa;
      Curve             : constant Real :=
        ((Fd - Fb) / (Td - 1.0) - Slope) / Td;
      T                 : Real :=
        (if Opposite_Signs (Curve, Fa) then 1.0 else 0.0);
      Value, Derivative : Real;
   begin
      for J in 1 .. Steps loop
         Value := Fa + T * (Slope + Curve * (T - 1.0));
         Derivative := Slope + Curve * (2.0 * T - 1.0);
         T := T - Value / Derivative;
      end loop;
      return (1.0 - T) * Lo.X + T * Hi.X;
   end Quadratic;
   procedure Retain is
   begin
      if History > 0 then
         E := D;
      end if;
      History := Natural'Min (History + 1, 2);
      if Opposite_Signs (Lo.Y, Fx) then
         D := Hi;
         Hi := (X, Fx);
      else
         D := Lo;
         Lo := (X, Fx);
      end if;
      Phase := (if Phase = 0 or else Phase = 4 then 1 else Phase + 1);
   end Retain;
   function Secant (Left, Right : Point) return Real is
      Scale : constant Real := Fmax (abs Left.Y, abs Right.Y);
      Fa    : constant Real := Left.Y / Scale;
      Fb    : constant Real := Right.Y / Scale;
      T     : constant Real := -Fa / (Fb - Fa);
   begin
      return (1.0 - T) * Left.X + T * Right.X;
   end Secant;
begin
   Begin_Run (A, B, O, S, Done, Result);
   if Done then
      return Result;
   end if;
   Lo := (S.Lo, S.F_Lo);
   Hi := (S.Hi, S.F_Hi);
   loop
      Prepare;
      if Done then
         return Result;
      end if;
      X := Next_X;
      S.Evaluations := S.Evaluations + 1;
      Fx := F (X);
      if not Is_Finite (Fx) then
         return (Non_Finite_Value, (Non_Finite_Value, X, Fx));
      elsif Fx = 0.0 then
         return (Ok, (X, Fx, Lo.X, Hi.X, I, S.Evaluations, Exact_Zero));
      end if;
      Retain;
   end loop;
end TOMS748;
