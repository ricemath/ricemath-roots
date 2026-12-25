separate (Ricemath_Roots.Generic_Systems.Solve.Round.Steps)
procedure Trial (W : in out Workspace; Fnorm2 : Real; Ratio : out Real) is
   N                        : constant Natural := W.N;
   Pt                       : Vector (1 .. N);
   Res                      : Vector (1 .. N);
   Kind                     : Eval_Kind;
   S                        : Real;
   Pred, Actual, Pred_Norm2 : Real;
begin
   for J in 1 .. N loop
      W.Xn (J) := W.X (J) + W.Sc (J) * W.P (J);
   end loop;
   Pt := W.Xn (1 .. N);
   W.Iters := W.Iters + 1;
   Eval (W, Pt, Res, Kind);
   W.Fnw (1 .. N) := Res;
   for I in 1 .. N loop
      S := 0.0;
      for J in 1 .. N loop
         S := S + W.Jac ((I - 1) * N + J) * W.P (J);
      end loop;
      W.T (I) := S;
   end loop;
   Ratio := -1.0;
   if Kind = Good then
      Pred_Norm2 := 0.0;
      for I in 1 .. N loop
         S := W.Fv (I) + W.T (I);
         Pred_Norm2 := Pred_Norm2 + S * S;
      end loop;
      Pred := Fnorm2 - Pred_Norm2;
      Actual := Fnorm2 - Dot (W.Fnw, W.Fnw, N);
      if Pred > 0.0 then
         Ratio := Actual / Pred;
      elsif Actual > 0.0 then
         Ratio := 1.0;
      end if;
   end if;
end Trial;
