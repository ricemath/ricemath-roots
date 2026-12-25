separate (Ricemath_Roots.Generic_Systems.Solve)
function Finish (W : Workspace; S : Loop_State) return System_Outcome is
   Root   : System_Root :=
     (Stop                 => S.Stop,
      Residual             => Max_Abs (W.Fv, W.N),
      Condition            => S.Cond,
      Iterations           => W.Iters,
      Evaluations          => W.Evals,
      Jacobian_Evaluations => W.Jevals,
      N                    => W.N,
      X                    => [others => 0.0],
      F                    => [others => 0.0]);
   Result : System_Outcome;
begin
   if W.Fail = Invalid_Input then
      Result := (Status => Invalid_Input, Reason => W.Reason);
   elsif W.Fail = Non_Finite_Value then
      Result :=
        (Status => Non_Finite_Value, X => W.Bad_X, Value => W.Bad_Value);
   else
      Root.X (1 .. W.N) := W.X (1 .. W.N);
      Root.F (1 .. W.N) := W.Fv (1 .. W.N);
      Result := (Status => Ok, Root => Root);
   end if;
   return Result;
end Finish;
