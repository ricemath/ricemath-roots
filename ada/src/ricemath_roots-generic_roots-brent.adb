separate (Ricemath_Roots.Generic_Roots)
function Brent
  (A, B : Real; O : Options := Default_Options) return Root_Outcome
is
   use Ops;
   procedure Begin_Run is new Start (F);
   Inf                                                           :
     constant Real := Next_Up (Real'Last);
   S                                                             :
     Bracket_Info;
   Done                                                          : Boolean;
   Result                                                        :
     Root_Outcome;
   --  Xb is the best estimate, Xc the opposite-sign end, Xa the previous one.
   Xa, Xb, Xc, Fa, Fb, Fc, Step, Prev_Step, Interp_Width, Lo, Hi : Real;
   I                                                             :
     Interfaces.Unsigned_32 := 0;

   procedure Choose_Step (Half, Min_Step : Real);
   function Next_X (Half, Min_Step : Real) return Real;
   procedure Order;
   function Proposal return Real;
   function Reserve return Boolean;

   procedure Choose_Step (Half, Min_Step : Real) is
      Tried : constant Boolean :=
        abs Prev_Step > Min_Step
        and then not Reserve
        and then abs Fa > abs Fb
        and then Hi - Lo <= Interp_Width * 0.5;
      Prop  : constant Real := (if Tried then Proposal else 0.0);
   begin
      if Tried
        and then Is_Finite (Prop)
        and then abs Prop
                 < Fmin (1.5 * abs Half - Min_Step * 0.5, abs Prev_Step * 0.5)
        and then Prop * Half > 0.0
      then
         Interp_Width := Hi - Lo;
         Prev_Step := Step;
         Step := Prop;
      else
         Interp_Width := Inf;
         Step := Half;
         Prev_Step := Half;
      end if;
   end Choose_Step;

   function Current (Stop : Stop_Reason) return Root_Outcome
   is (Ok, (Xb, Fb, Lo, Hi, I, S.Evaluations, Stop));
   function Next_X (Half, Min_Step : Real) return Real is
      X : Real :=
        Xb
        + (if abs Step < Min_Step then Copy_Sign (Min_Step, Half) else Step);
   begin
      if X = Xb then
         X := (if Xb < Xc then Next_Up (Xb) else Next_Down (Xb));
      end if;
      --  Also handles overflow in the arithmetic of an interpolation.
      return (if Lo < X and then X < Hi then X else Midpoint (Xb, Xc));
   end Next_X;

   procedure Order is
   begin
      if not Opposite_Signs (Fb, Fc) then
         Xc := Xa;
         Fc := Fa;
         Step := Xb - Xa;
         Prev_Step := Step;
      end if;
      if abs Fc < abs Fb then
         Xa := Xb;
         Fa := Fb;
         Xb := Xc;
         Fb := Fc;
         Xc := Xa;
         Fc := Fa;
      end if;
      Lo := (if Xb < Xc then Xb else Xc);
      Hi := (if Xb < Xc then Xc else Xb);
   end Order;

   --  Inverse quadratic or secant proposal on scaled ordinates.
   function Proposal return Real is
      Scale : constant Real := Fmax (Fmax (abs Fa, abs Fb), abs Fc);
      Ya    : constant Real := Fa / Scale;
      Yb    : constant Real := Fb / Scale;
      Yc    : constant Real := Fc / Scale;
   begin
      return
        (if Xa = Xc
         then (Xc - Xb) * (Yb / (Yb - Yc))
         else
           (Xa - Xb)
           * (Yb / (Yb - Ya))
           * (Yc / (Yc - Ya))
           + (Xc - Xb) * (Yb / (Yb - Yc)) * (Ya / (Ya - Yc)));
   end Proposal;

   --  Keep enough of the budget to finish by bisection.
   function Reserve return Boolean
   is (O.Xtol > 0.0
       and then Real (O.Max_Iter - I)
                <= Real'Ceiling (Log2_T ((Hi - Lo) / O.Xtol)) + 2.0);

   Half, Min_Step, X, Fx : Real;
begin
   Begin_Run (A, B, O, S, Done, Result);
   Xa := S.Lo;
   Xb := S.Hi;
   Fa := S.F_Lo;
   Fb := S.F_Hi;
   Xc := Xa;
   Fc := Fa;
   Step := Xb - Xa;
   Prev_Step := Step;
   Interp_Width := Inf;
   while not Done loop
      Order;
      if Converged (O, Lo, Hi, Xb) then
         Result := Current (Tolerance);
         Done := True;
      elsif Next_Up (Lo) = Hi then
         Result := Current (No_Progress);
         Done := True;
      elsif I = O.Max_Iter then
         Result :=
           (Iteration_Limit, (Iteration_Limit, Xb, Lo, Hi, I, S.Evaluations));
         Done := True;
      else
         Half := Midpoint (Xb, Xc) - Xb;
         Min_Step := Tolerance (O, Xb) * 0.5;
         Choose_Step (Half, Min_Step);
         X := Next_X (Half, Min_Step);
         I := I + 1;
         S.Evaluations := S.Evaluations + 1;
         Fx := F (X);
         if not Is_Finite (Fx) then
            Result := (Non_Finite_Value, (Non_Finite_Value, X, Fx));
            Done := True;
         elsif Fx = 0.0 then
            Result := (Ok, (X, Fx, Lo, Hi, I, S.Evaluations, Exact_Zero));
            Done := True;
         else
            Xa := Xb;
            Fa := Fb;
            Xb := X;
            Fb := Fx;
         end if;
      end if;
   end loop;
   return Result;
end Brent;
