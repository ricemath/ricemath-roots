separate (Ricemath_Roots.Generic_Systems.Solve.Round.Direction)
procedure Factor
  (W : in out Workspace; Singular : out Boolean; Cond : out Real)
is
   procedure Pivot (W : in out Workspace; K : Positive; Best_Sq : out Real);
   procedure Pivot (W : in out Workspace; K : Positive; Best_Sq : out Real)
   is separate;
   procedure Reflect (W : in out Workspace; K : Positive);
   procedure Reflect (W : in out Workspace; K : Positive) is separate;
   N       : constant Natural := W.N;
   Best_Sq : Real;
   Norm    : Real;
   X0      : Real;
   Alpha   : Real;
begin
   W.Qr (1 .. N * N) := W.Jac (1 .. N * N);
   for K in 1 .. N loop
      W.Perm (K) := K;
   end loop;
   for K in 1 .. N loop
      Pivot (W, K, Best_Sq);
      Norm := Sqrt (Best_Sq);
      if Norm /= Norm or else Norm <= 0.0 then
         W.Rd (K) := 0.0;
         W.Beta (K) := 0.0;
      else
         X0 := W.Qr ((K - 1) * N + K);
         Alpha := (if X0 > 0.0 then -Norm else Norm);
         W.Qr ((K - 1) * N + K) := X0 - Alpha;
         W.Rd (K) := Alpha;
         W.Beta (K) := 1.0 / (Norm * (Norm + abs X0));
         Reflect (W, K);
      end if;
   end loop;
   declare
      Big   : constant Real := abs W.Rd (1);
      Small : constant Real := abs W.Rd (N);
   begin
      Singular := Small /= Small or else Small <= Real (N) * Eps * Big;
      Cond := (if Singular then Infinity else Big / Small);
   end;
end Factor;
