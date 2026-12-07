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

   procedure Choose_Step (Half, Min_Step : Real) is separate;

   function Current (Stop : Stop_Reason) return Root_Outcome
   is (Ok, (Xb, Fb, Lo, Hi, I, S.Evaluations, Stop));
   function Next_X (Half, Min_Step : Real) return Real is separate;

   procedure Order is separate;

   function Proposal return Real is separate;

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
