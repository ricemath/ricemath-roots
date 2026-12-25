separate (Ricemath_Roots.Generic_Systems.Solve.Round)
procedure Steps
  (W : in out Workspace; O : System_Options; S : in out Loop_State)
is
   procedure Accept_Step (W : in out Workspace);
   procedure Accept_Step (W : in out Workspace) is separate;
   procedure Dogleg (W : in out Workspace; Newton : Boolean; D, Gg, Tt : Real);
   procedure Dogleg (W : in out Workspace; Newton : Boolean; D, Gg, Tt : Real)
   is separate;
   procedure Trial (W : in out Workspace; Fnorm2 : Real; Ratio : out Real);
   procedure Trial (W : in out Workspace; Fnorm2 : Real; Ratio : out Real)
   is separate;
   N                        : constant Natural := W.N;
   Leave                    : Boolean := False;
   Pnorm, Ratio, Tiny, Fmax : Real;
   function Small_Stop (W : Workspace; O : System_Options) return System_Stop
   is (if Max_Abs (W.Fv, W.N) <= Sqrt (Rmax (O.F_Tol, Eps))
       then Step
       else No_Progress);
begin
   while not Leave and then not S.Done loop
      Dogleg (W, not S.Singular, S.D, S.Gg, S.Tt);
      Pnorm := Sqrt (Dot (W.P, W.P, N));
      if W.Evals >= O.Max_Evals then
         S.Stop := Evaluation_Limit;
         S.Done := True;
      else
         Trial (W, S.Fnorm2, Ratio);
         S.D := Update_Radius (S.D, Ratio, Pnorm);
         Tiny := O.X_Tol * Rmax (Scaled_Norm (W), 1.0);
         if Ratio > 1.0E-4 then
            Accept_Step (W);
            S.Fnorm2 := Dot (W.Fv, W.Fv, N);
            S.Updates := S.Updates + 1;
            S.Rejects := 0;
            Fmax := Max_Abs (W.Fv, N);
            if Fmax <= O.F_Tol then
               S.Stop := Residual;
               S.Done := True;
            elsif Pnorm <= O.X_Tol * Rmax (Scaled_Norm (W), 1.0) then
               S.Stop := Small_Stop (W, O);
               S.Done := True;
            else
               S.Need_Jac := S.Updates >= N;
               Leave := True;
            end if;
         else
            S.Rejects := S.Rejects + 1;
            if S.D <= Tiny then
               S.Stop := Small_Stop (W, O);
               S.Done := True;
            elsif S.Rejects >= 2 and then S.Updates > 0 then
               S.Need_Jac := True;
               Leave := True;
            end if;
         end if;
      end if;
   end loop;
end Steps;
