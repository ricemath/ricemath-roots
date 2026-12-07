separate (Ricemath_Roots.Generic_Roots)
function TOMS748
  (A, B : Real; O : Options := Default_Options) return Root_Outcome
is
   use Ops;
   procedure Begin_Run is new Start (F);
   type Point is record
      X, Y : Real;
   end record;
   S               : Bracket_Info;
   N               : Interfaces.Unsigned_32 renames S.Evaluations;
   Done            : Boolean;
   Result          : Root_Outcome;
   Lo, Hi, D, E, U : Point;
   I               : Interfaces.Unsigned_32 := 0;
   Phase           : Natural range 0 .. 4 := 0;
   Old_Half, X, Fx : Real := 0.0;
   function Next_X return Real;
   function Quadratic (Steps : Positive) return Real;
   function Secant return Real;
   function Cubic return Real;
   function Cubic return Real
   is (Inverse_Cubic ([Lo.X, Hi.X, D.X, E.X], [Lo.Y, Hi.Y, D.Y, E.Y]));
   function Next_X return Real is
      M      : constant Real := Midpoint (Lo.X, Hi.X);
      Half   : constant Real := Hi.X * 0.5 - Lo.X * 0.5;
      Margin : constant Real := Fmin (Tolerance (O, U.X) * 0.5, Half * 0.5);
      C      : Real := M;
      Step   : Real;
   begin
      case Phase is
         when 0     =>
            C := Secant;

         when 1 | 2 =>
            C := Cubic;
            if not (Lo.X < C and then C < Hi.X) then
               C := Quadratic (Phase + 1);
            end if;

         when 3     =>
            Step := 2.0 * (Secant - U.X);
            if abs Step <= Half and then abs Step >= Half * 0.5 then
               C := U.X + Step;
            end if;

         when 4     =>
            null;
      end case;
      if not (Lo.X <= C and then C <= Hi.X) then
         C := M;
      end if;
      return
        Fmin
          (Fmax (C, Fmax (Lo.X + Margin, Next_Up (Lo.X))),
           Fmin (Hi.X - Margin, Next_Down (Hi.X)));
   end Next_X;

   function Quadratic (Steps : Positive) return Real
   is (Quadratic_Root (Lo.X, Lo.Y, Hi.X, Hi.Y, D.X, D.Y, Steps));
   function Secant return Real is
      Scale : constant Real := Fmax (abs Lo.Y, abs Hi.Y);
      Fa    : constant Real := Lo.Y / Scale;
      Fb    : constant Real := Hi.Y / Scale;
      T     : constant Real := -Fa / (Fb - Fa);
   begin
      return (1.0 - T) * Lo.X + T * Hi.X;
   end Secant;
begin
   Begin_Run (A, B, O, S, Done, Result);
   Lo := (S.Lo, S.F_Lo);
   Hi := (S.Hi, S.F_Hi);
   D := Lo; --  Duplicate history disables the cubic until two discards.
   E := Lo;
   while not Done loop
      U := (if abs Lo.Y <= abs Hi.Y then Lo else Hi);
      if Converged (O, Lo.X, Hi.X, U.X) then
         Result := (Ok, (U.X, U.Y, Lo.X, Hi.X, I, N, Tolerance));
         Done := True;
      elsif Next_Up (Lo.X) >= Hi.X then
         Result := (Ok, (U.X, U.Y, Lo.X, Hi.X, I, N, No_Progress));
         Done := True;
      else
         if Phase = 4 and then Hi.X - Lo.X <= Old_Half then
            Phase := 1;
         end if;
         if Phase <= 1 and then I = O.Max_Iter then
            Result :=
              (Iteration_Limit, (Iteration_Limit, U.X, Lo.X, Hi.X, I, N));
            Done := True;
         else
            if Phase <= 1 then
               I := I + 1;
               Old_Half := Hi.X * 0.5 - Lo.X * 0.5;
            end if;
            X := Next_X;
            N := N + 1;
            Fx := F (X);
            if not Is_Finite (Fx) then
               Result := (Non_Finite_Value, (Non_Finite_Value, X, Fx));
               Done := True;
            elsif Fx = 0.0 then
               Result := (Ok, (X, Fx, Lo.X, Hi.X, I, N, Exact_Zero));
               Done := True;
            else
               E := D;
               if Opposite_Signs (Lo.Y, Fx) then
                  D := Hi;
                  Hi := (X, Fx);
               else
                  D := Lo;
                  Lo := (X, Fx);
               end if;
               Phase := (if Phase = 0 or else Phase = 4 then 1 else Phase + 1);
            end if;
         end if;
      end if;
   end loop;
   return Result;
end TOMS748;
