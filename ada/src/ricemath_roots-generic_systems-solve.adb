separate (Ricemath_Roots.Generic_Systems)
function Solve (X0 : Vector; O : System_Options) return System_Outcome is
   function Check
     (X0 : Vector; O : System_Options; Reason : out System_Reason)
      return Boolean;
   function Check
     (X0 : Vector; O : System_Options; Reason : out System_Reason)
      return Boolean
   is separate;
   procedure Eval
     (W    : in out Workspace;
      Pt   : Vector;
      Res  : out Vector;
      Kind : out Eval_Kind);
   procedure Eval
     (W    : in out Workspace;
      Pt   : Vector;
      Res  : out Vector;
      Kind : out Eval_Kind)
   is separate;
   function Finish (W : Workspace; S : Loop_State) return System_Outcome;
   function Finish (W : Workspace; S : Loop_State) return System_Outcome
   is separate;
   procedure Round
     (W : in out Workspace; O : System_Options; S : in out Loop_State);
   procedure Round
     (W : in out Workspace; O : System_Options; S : in out Loop_State)
   is separate;
   procedure Set_Scales (W : in out Workspace; O : System_Options);
   procedure Set_Scales (W : in out Workspace; O : System_Options) is separate;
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
