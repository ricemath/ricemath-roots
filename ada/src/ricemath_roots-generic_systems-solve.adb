separate (Ricemath_Roots.Generic_Systems)
   --  State of the outer loop.
   type Loop_State is record
      Done      : Boolean := False;
      Stop      : System_Stop := Residual;
      Need_Jac  : Boolean := True;
      Rejects   : Natural := 0;
      Updates   : Natural := 0;
      Fnorm2, D : Real := 0.0;
      Cond      : Real := 0.0;
      Singular  : Boolean := False;
      Gg, Tt    : Real := 0.0;
   end record;

   function Small_Stop (W : Workspace; O : System_Options) return System_Stop
   is (if Max_Abs (W.Fv, W.N) <= Sqrt (Rmax (O.F_Tol, Eps))
       then Step
       else No_Progress);

   W      : Workspace;
   S      : Loop_State;
   Reason : System_Reason;
   Kind   : Eval_Kind;
   Res    : Vector (1 .. X0'Length);
   Result : System_Outcome;
begin
   W.N := X0'Length;
   if not Check (X0, O, Reason) then
      Result := (Status => Invalid_Input, Reason => Reason);
   else
      W.X (1 .. W.N) := X0;
      Set_Scales (W, O);
      Eval (W, X0, Res, Kind);
      W.Fv (1 .. W.N) := Res;
      if Kind = Refused then
         Result := (Status => Invalid_Input, Reason => Start_Refused);
      elsif Kind = Not_Finite then
         Result :=
           (Status => Non_Finite_Value, X => W.Bad_X, Value => W.Bad_Value);
      else
         S.Fnorm2 := Dot (W.Fv, W.Fv, W.N);
         S.D := 100.0 * Rmax (Scaled_Norm (W), 1.0);
         S.Cond := Infinity;
         while not S.Done loop
            Round (W, O, S);
         end loop;
         Result := Finish (W, S);
      end if;
   end if;
   return Result;
end Solve;
