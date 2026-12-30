separate (Ricemath_Roots.Generic_Systems.Solve)
procedure Round
  (W : in out Workspace; O : System_Options; S : in out Loop_State)
is
   procedure Direction
     (W        : in out Workspace;
      Singular : out Boolean;
      Cond     : out Real;
      Gg       : out Real;
      Tt       : out Real);
   procedure Direction
     (W        : in out Workspace;
      Singular : out Boolean;
      Cond     : out Real;
      Gg       : out Real;
      Tt       : out Real)
   is separate;
   procedure Refresh
     (W : in out Workspace; O : System_Options; Proceed : out Boolean);
   procedure Refresh
     (W : in out Workspace; O : System_Options; Proceed : out Boolean)
   is separate;
   procedure Steps
     (W : in out Workspace; O : System_Options; S : in out Loop_State);
   procedure Steps
     (W : in out Workspace; O : System_Options; S : in out Loop_State)
   is separate;
   Jac_Ok : Boolean := True;
begin
   if Max_Abs (W.Fv, W.N) <= O.F_Tol then
      S.Stop := Residual;
      S.Done := True;
   else
      if S.Need_Jac then
         Refresh (W, O, Jac_Ok);
         if not Jac_Ok then
            S.Stop := Evaluation_Limit;
            S.Done := True;
         else
            S.Updates := 0;
            S.Rejects := 0;
         end if;
      end if;
      if not S.Done then
         Direction (W, S.Singular, S.Cond, S.Gg, S.Tt);
         if S.Gg /= S.Gg or else S.Gg <= 0.0 then
            S.Stop := No_Progress;
            S.Done := True;
         else
            Steps (W, O, S);
         end if;
      end if;
   end if;
end Round;
