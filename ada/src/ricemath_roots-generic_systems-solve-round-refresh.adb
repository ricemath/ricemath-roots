separate (Ricemath_Roots.Generic_Systems.Solve.Round)
procedure Refresh
  (W : in out Workspace; O : System_Options; Proceed : out Boolean)
is
   procedure Column
     (W    : in out Workspace;
      O    : System_Options;
      J    : Positive;
      Done : out Boolean);
   procedure Column
     (W    : in out Workspace;
      O    : System_Options;
      J    : Positive;
      Done : out Boolean)
   is separate;
   N    : constant Natural := W.N;
   Done : Boolean;
begin
   Proceed := True;
   if Use_Jac then
      declare
         Pt      : constant Vector := W.X (1 .. N);
         Jx      : Vector (1 .. N * N);
         Allowed : Boolean;
      begin
         W.Jevals := W.Jevals + 1;
         Jac (Pt, Jx, Allowed);
         if not Allowed then
            W.Fail := Invalid_Input;
            W.Reason := Jacobian_Refused;
         elsif not (for all V of Jx => Is_Finite (V)) then
            W.Fail := Invalid_Input;
            W.Reason := Jacobian_Not_Finite;
         else
            for K in 1 .. N * N loop
               W.Jac (K) := Jx (K) * W.Sc ((K - 1) mod N + 1);
            end loop;
         end if;
         Proceed := W.Fail = Ok;
      end;
   elsif Interfaces.Unsigned_64 (W.Evals) + Interfaces.Unsigned_64 (N)
     > Interfaces.Unsigned_64 (O.Max_Evals)
   then
      Proceed := False;
   else
      for J in 1 .. N loop
         if Proceed then
            Column (W, O, J, Done);
            if not Done then
               if W.Fail = Ok then
                  W.Fail := Invalid_Input;
                  W.Reason := Step_Refused;
               end if;
               Proceed := False;
            end if;
         end if;
      end loop;
   end if;
end Refresh;
