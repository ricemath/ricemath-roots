separate (Ricemath_Roots.Generic_Systems.Solve)
procedure Column
  (W    : in out Workspace;
   O    : System_Options;
   J    : Positive;
   Done : out Boolean)
is
   N    : constant Natural := W.N;
   Xj   : constant Real := W.X (J);
   H0   : constant Real :=
     (if O.Has_Step
      then O.Step (J)
      else Sqrt (Eps) * Rmax (abs Xj, W.Sc (J)));
   H    : Real;
   Pt   : Vector (1 .. N);
   Res  : Vector (1 .. N);
   Kind : Eval_Kind;
   Try  : Natural := 0;
begin
   Done := False;
   while not Done and then Try < 2 and then W.Fail = Ok loop
      Try := Try + 1;
      H := (if Try = 1 then H0 else -H0);
      Pt := W.X (1 .. N);
      Pt (J) := Xj + H;
      H := Pt (J) - Xj;
      Eval (W, Pt, Res, Kind);
      if Kind = Good then
         for I in 1 .. N loop
            W.Jac ((I - 1) * N + J) :=
              (Res (I) - W.Fv (I)) / H * W.Sc (J);
         end loop;
         Done := True;
      elsif Kind = Not_Finite then
         W.Fail := Non_Finite_Value;
      end if;
   end loop;
end Column;
