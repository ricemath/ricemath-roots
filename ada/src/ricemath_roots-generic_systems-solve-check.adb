separate (Ricemath_Roots.Generic_Systems.Solve)
function Check
  (X0 : Vector; O : System_Options; Reason : out System_Reason) return Boolean
is
   function Positive_Finite (V : Vector; N : Natural) return Boolean;
   function Positive_Finite (V : Vector; N : Natural) return Boolean
   is separate;
   N    : constant Natural := X0'Length;
   Good : Boolean := True;
begin
   Reason := Bad_Count;
   if N = 0 or else N > Many then
      Good := False;
   else
      for V of X0 loop
         if not Is_Finite (V) then
            Good := False;
            Reason := Bad_Start;
         end if;
      end loop;
      if Good
        and then (not Is_Finite (O.F_Tol)
                  or else O.F_Tol < 0.0
                  or else not Is_Finite (O.X_Tol)
                  or else O.X_Tol < 0.0)
      then
         Good := False;
         Reason := Bad_Tolerance;
      elsif Good and then O.Max_Evals = 0 then
         Good := False;
         Reason := Bad_Max_Evals;
      elsif Good and then O.Has_Scale and then not Positive_Finite (O.Scale, N)
      then
         Good := False;
         Reason := Bad_Scale;
      elsif Good and then O.Has_Step and then not Positive_Finite (O.Step, N)
      then
         Good := False;
         Reason := Bad_Step;
      end if;
   end if;
   return Good;
end Check;
