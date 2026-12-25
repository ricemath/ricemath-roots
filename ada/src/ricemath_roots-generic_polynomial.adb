with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Roots.Generic_Polynomial
  with SPARK_Mode => Off
is
   --  Free floating inputs include NaN and infinities, as in Rust.
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   use type Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_64;
   Split_Factor : constant Real :=
     Real'Scaling (1.0, (Real'Machine_Mantissa + 1) / 2) + 1.0;
   function Is_Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);
   function Add (A, B : Complex) return Complex
   is ((A.Re + B.Re, A.Im + B.Im));
   function Sub (A, B : Complex) return Complex
   is ((A.Re - B.Re, A.Im - B.Im));
   function Mul (A, B : Complex) return Complex;
   function Div (A, D : Complex) return Complex;
   function Cabs (A : Complex) return Real;
   function Conj (A : Complex) return Complex
   is ((A.Re, -A.Im));
   function Is_Zero (A : Complex) return Boolean
   is (A.Re = 0.0 and then A.Im = 0.0);
   function Is_Finite_C (A : Complex) return Boolean
   is (Is_Finite (A.Re) and then Is_Finite (A.Im));
   function Fail (Reason : Invalid_Reason) return Outcome;
   function Fail (E : Error_Info) return Outcome;
   function Hull_Index (T : Real; Limit : Natural) return Natural;
   --  Value, derivative and error-bound sum of a polynomial at Z (Horner).
   procedure Horner
     (C   : Real_Array;
      Rev : Boolean;
      Z   : Complex;
      P   : out Complex;
      Dp  : out Complex;
      B   : out Real);
   --  The Newton ratio p / p' and whether |p| is at or below the bound.
   procedure Newton_Ratio
     (C : Real_Array; Z : Complex; Ratio : out Complex; Ok : out Boolean);
   function Polish (X0, B, C, D : Real) return Real;
   function Refine (C : Real_Array; Z0 : Complex) return Complex;
   --  Error of a product: P is the rounded product A * B.
   function Product_Error (A, B, P : Real) return Real;
   procedure Aberth_Step (Z : in out Complex_Array; K : Natural; Nk : Complex);
   procedure Snap_Real
     (C : Real_Array; Z : in out Complex_Array; Flags : in out Real_Array);
   procedure Start_Values
     (C    : Real_Array;
      Z    : in out Complex_Array;
      Lnv  : in out Real_Array;
      Hull : in out Real_Array);
   procedure Sweeps
     (C        : Real_Array;
      Z        : in out Complex_Array;
      Flags    : in out Real_Array;
      Max_Iter : Interfaces.Unsigned_32;
      Result   : out Outcome);
   function Upper_Hull
     (C : Real_Array; Lnv, Hull : in out Real_Array) return Natural;

   procedure Aberth_Step (Z : in out Complex_Array; K : Natural; Nk : Complex)
   is
      One  : constant Complex := (1.0, 0.0);
      Zk   : constant Complex := Z (K);
      S    : Complex := (0.0, 0.0);
      W    : Complex;
      Step : Real;
   begin
      for J in Z'Range loop
         if J /= K then
            S := Add (S, Div (One, Sub (Zk, Z (J))));
         end if;
      end loop;
      W := Div (Nk, Sub (One, Mul (Nk, S)));
      if Is_Finite_C (W) then
         Z (K) := Sub (Zk, W);
      else
         --  Not finite (a repeated point, or p' = 0): move a fixed step.
         Step := Math.Sqrt (Real'Model_Epsilon) * (Cabs (Zk) + 1.0);
         Z (K) := Add (Zk, (0.6 * Step, 0.8 * Step));
      end if;
   end Aberth_Step;

   function Cabs (A : Complex) return Real is
      X     : constant Real := abs A.Re;
      Y     : constant Real := abs A.Im;
      Big   : constant Real := Real'Max (X, Y);
      Small : constant Real := Real'Min (X, Y);
   begin
      if not Is_Finite (Big) or else Big = 0.0 then
         return Big;
      end if;
      return Big * Math.Sqrt (1.0 + (Small / Big) * (Small / Big));
   end Cabs;

   function Cubic_Roots (A, B, C, D : Real) return Outcome is
      Bn        : constant Real := B / A;
      Cn        : constant Real := C / A;
      Dn        : constant Real := D / A;
      Radius    : Real;
      function F (X : Real) return Real
      is (((X + Bn) * X + Cn) * X + Dn);
      function Solve is new Solver.Brent (F);
      O         : Options := Solver.Default_Options;
      Found     : Solver.Root_Outcome;
      R, Q1, Q0 : Real;
      Quad      : Outcome;
      Z         : Complex;
      Result    : Outcome;
   begin
      if not (Is_Finite (A)
              and then Is_Finite (B)
              and then Is_Finite (C)
              and then Is_Finite (D))
      then
         return Fail (Bad_Coefficients);
      elsif A = 0.0 then
         return Fail (Zero_Leading);
      end if;
      Radius := 1.0 + Real'Max (Real'Max (abs Bn, abs Cn), abs Dn);
      if not Is_Finite (Radius) then
         return Fail (Large_Coefficients);
      end if;
      O.Xtol := 0.0;
      O.Max_Iter := 400;
      Found := Solve (-Radius, Radius, O);
      if Found.Status /= Ok then
         return Fail (Found.Error);
      end if;
      R := Polish (Found.Root.Root, Bn, Cn, Dn);
      Q1 := Bn + R;
      Q0 := Cn + R * Q1;
      if R /= 0.0 and then abs (R * Q1) > abs Cn then
         Q0 := -Dn / R;
      end if;
      Quad := Quadratic_Roots (1.0, Q1, Q0);
      if Quad.Status /= Ok then
         return Quad;
      end if;
      Result :=
        (Ok,
         (3,
          [R, Quad.Small.Re (0), Quad.Small.Re (1)],
          [0.0, Quad.Small.Im (0), Quad.Small.Im (1)]),
         0);
      if Result.Small.Im (1) /= 0.0 then
         --  A complex pair: refine one root against the whole cubic.
         Z :=
           Refine
             ([Dn, Cn, Bn, 1.0], (Result.Small.Re (1), Result.Small.Im (1)));
         Result.Small.Re := [R, Z.Re, Z.Re];
         Result.Small.Im := [0.0, Z.Im, -Z.Im];
      end if;
      return Result;
   end Cubic_Roots;

   function Div (A, D : Complex) return Complex is
      R, Den : Real;
   begin
      if abs D.Re >= abs D.Im then
         R := D.Im / D.Re;
         Den := D.Re + D.Im * R;
         return ((A.Re + A.Im * R) / Den, (A.Im - A.Re * R) / Den);
      end if;
      R := D.Re / D.Im;
      Den := D.Re * R + D.Im;
      return ((A.Re * R + A.Im) / Den, (A.Im * R - A.Re) / Den);
   end Div;

   function Fail (E : Error_Info) return Outcome is
      Result : Outcome (E.Status);
   begin
      Result.Error := E;
      return Result;
   end Fail;

   function Fail (Reason : Invalid_Reason) return Outcome
   is (Fail (Error_Info'(Invalid_Input, Reason)));

   procedure Horner
     (C   : Real_Array;
      Rev : Boolean;
      Z   : Complex;
      P   : out Complex;
      Dp  : out Complex;
      B   : out Real)
   is
      N  : constant Natural := C'Length - 1;
      Az : constant Real := Cabs (Z);
      function Coef (I : Natural) return Real
      is (if Rev then C (C'First + N - I) else C (C'First + I));
   begin
      P := (Coef (N), 0.0);
      Dp := (0.0, 0.0);
      B := abs Coef (N);
      for I in reverse 0 .. N - 1 loop
         Dp := Add (Mul (Dp, Z), P);
         P := Mul (P, Z);
         P.Re := P.Re + Coef (I);
         B := B * Az + abs Coef (I);
      end loop;
   end Horner;

   function Hull_Index (T : Real; Limit : Natural) return Natural is
   begin
      for I in 0 .. Limit loop
         if Real (I) >= T then
            return I;
         end if;
      end loop;
      return Limit;
   end Hull_Index;

   function Mul (A, B : Complex) return Complex
   is ((A.Re * B.Re - A.Im * B.Im, A.Re * B.Im + A.Im * B.Re));

   procedure Newton_Ratio
     (C : Real_Array; Z : Complex; Ratio : out Complex; Ok : out Boolean)
   is
      N             : constant Natural := C'Length - 1;
      Nt            : constant Real := Real (N);
      Tol           : constant Real := 4.0 * Nt * Real'Model_Epsilon;
      P, Dp, W, Den : Complex;
      B             : Real;
   begin
      if Cabs (Z) <= 1.0 then
         Horner (C, False, Z, P, Dp, B);
         if Is_Zero (P) then
            Ratio := (0.0, 0.0);
            Ok := True;
         else
            Ratio := Div (P, Dp);
            Ok := Cabs (P) <= Tol * B;
         end if;
      else
         W := Div ((1.0, 0.0), Z);
         Horner (C, True, W, P, Dp, B);
         if Is_Zero (P) then
            Ratio := (0.0, 0.0);
            Ok := True;
         else
            Den := Sub (Mul ((Nt, 0.0), P), Mul (W, Dp));
            Ratio := Div (Mul (Z, P), Den);
            Ok := Cabs (P) <= Tol * B;
         end if;
      end if;
   end Newton_Ratio;

   function Polish (X0, B, C, D : Real) return Real is
      X             : Real := X0;
      F, Df, Nx, Nf : Real;
   begin
      for Step in 1 .. 2 loop
         F := ((X + B) * X + C) * X + D;
         Df := (3.0 * X + 2.0 * B) * X + C;
         Nx := X - F / Df;
         Nf := ((Nx + B) * Nx + C) * Nx + D;
         if Is_Finite (Nx) and then abs Nf <= abs F then
            X := Nx;
         end if;
      end loop;
      return X;
   end Polish;

   procedure Polynomial_Root_Errors
     (Coefficients : Real_Array;
      Roots        : Complex_Array;
      Errors       : out Real_Array;
      Result       : out Outcome)
   is
      N     : constant Natural := Coefficients'Length - 1;
      Ratio : Complex;
      Done  : Boolean;
      Inf   : Real := Real'Last;
   begin
      Inf := Inf * 2.0;
      Errors := [others => 0.0];
      Result := (Ok, (others => <>), 0);
      if N = 0 or else Roots'Length /= N or else Errors'Length /= N then
         Result := Fail (Bad_Error_Lengths);
         return;
      end if;
      for X of Coefficients loop
         if not Is_Finite (X) then
            Result := Fail (Bad_Polynomial);
            return;
         end if;
      end loop;
      if Coefficients (Coefficients'Last) = 0.0 then
         Result := Fail (Bad_Polynomial);
         return;
      end if;
      for K in 0 .. N - 1 loop
         Newton_Ratio (Coefficients, Roots (Roots'First + K), Ratio, Done);
         declare
            Size : constant Real := Cabs (Ratio);
         begin
            Errors (Errors'First + K) :=
              (if Size /= Size then Inf else Real (N) * Size);
         end;
      end loop;
   end Polynomial_Root_Errors;

   procedure Polynomial_Roots
     (Coefficients : Real_Array;
      Roots        : in out Complex_Array;
      Work         : in out Real_Array;
      O            : Options := Solver.Default_Options;
      Result       : out Outcome)
   is
      N : constant Natural := Coefficients'Length - 1;
      S : Natural := 0;
      V : constant Solver.Validation_Result := Solver.Validate (O);
   begin
      Result := (Ok, (others => <>), 0);
      if not V.Valid then
         Result := Fail (V.Reason);
         return;
      end if;
      if N = 0
        or else Roots'Length /= N
        or else Work'Length < Polynomial_Roots_Work_Len (N)
      then
         Result := Fail (Bad_Lengths);
         return;
      end if;
      for X of Coefficients loop
         if not Is_Finite (X) then
            Result := Fail (Bad_Polynomial);
            return;
         end if;
      end loop;
      if Coefficients (Coefficients'Last) = 0.0 then
         Result := Fail (Bad_Polynomial);
         return;
      end if;
      while Coefficients (Coefficients'First + S) = 0.0 loop
         S := S + 1;
      end loop;
      declare
         M  : constant Natural := N - S;
         W0 : constant Natural := Work'First;
         R0 : constant Natural := Roots'First;
      begin
         for I in M .. N - 1 loop
            Roots (R0 + I) := (0.0, 0.0);
         end loop;
         if M = 0 then
            return;
         end if;
         declare
            C : Real_Array renames
              Coefficients (Coefficients'First + S .. Coefficients'Last);
         begin
            if M = 1 then
               Roots (R0) := (-C (C'First) / C (C'First + 1), 0.0);
               return;
            end if;
            Start_Values
              (C,
               Roots (R0 .. R0 + M - 1),
               Work (W0 .. W0 + M),
               Work (W0 + M + 1 .. W0 + 2 * M + 1));
            Sweeps
              (C,
               Roots (R0 .. R0 + M - 1),
               Work (W0 + 2 * M + 2 .. W0 + 3 * M + 2),
               O.Max_Iter,
               Result);
            if Result.Status = Ok then
               Snap_Real
                 (C,
                  Roots (R0 .. R0 + M - 1),
                  Work (W0 + 2 * M + 2 .. W0 + 3 * M + 2));
            end if;
         end;
      end;
   end Polynomial_Roots;

   function Product_Error (A, B, P : Real) return Real is
      Ca : constant Real := Split_Factor * A;
      Ah : constant Real := Ca - (Ca - A);
      Al : constant Real := A - Ah;
      Cb : constant Real := Split_Factor * B;
      Bh : constant Real := Cb - (Cb - B);
      Bl : constant Real := B - Bh;
   begin
      return ((Ah * Bh - P) + Ah * Bl + Al * Bh) + Al * Bl;
   end Product_Error;

   function Quadratic_Roots (A, B, C : Real) return Outcome is
      M                                                      : constant Real :=
        Real'Max (Real'Max (abs A, abs B), abs C);
      E                                                      : Integer;
      An, Bn, Cn, Four_A, P, Dp, W, Dw, D, Q, X1, X2, Re, Im : Real;
   begin
      if not (Is_Finite (A) and then Is_Finite (B) and then Is_Finite (C)) then
         return Fail (Bad_Coefficients);
      elsif A = 0.0 then
         return Fail (Zero_Leading);
      end if;
      E := Real'Exponent (M);
      An := Real'Scaling (A, -E);
      Bn := Real'Scaling (B, -E);
      Cn := Real'Scaling (C, -E);
      if An = 0.0 then
         return Fail (Small_Leading);
      end if;
      Four_A := 4.0 * An;
      P := Bn * Bn;
      Dp := Product_Error (Bn, Bn, P);
      W := Four_A * Cn;
      Dw := Product_Error (Four_A, Cn, W);
      D := (P - W) + (Dp - Dw);
      if D < 0.0 then
         Re := -Bn / (2.0 * An);
         Im := Math.Sqrt (-D) / (2.0 * abs An);
         return (Ok, (2, [Re, Re, 0.0], [Im, -Im, 0.0]), 0);
      end if;
      Q := -(Bn + Real'Copy_Sign (Math.Sqrt (D), Bn)) * 0.5;
      X1 := 0.0;
      X2 := 0.0;
      if Q /= 0.0 then
         X1 := Q / An;
         X2 := Cn / Q;
      end if;
      return
        (Ok,
         (2, [Real'Min (X1, X2), Real'Max (X1, X2), 0.0], [others => 0.0]),
         0);
   end Quadratic_Roots;

   function Refine (C : Real_Array; Z0 : Complex) return Complex is
      Z, Nxt, Ratio, Pn, Pz, Dp : Complex;
      Ok                        : Boolean;
      B                         : Real;
   begin
      Z := Z0;
      for Step in 1 .. 2 loop
         Newton_Ratio (C, Z, Ratio, Ok);
         Nxt := Sub (Z, Ratio);
         Horner (C, False, Nxt, Pn, Dp, B);
         Horner (C, False, Z, Pz, Dp, B);
         if Is_Finite_C (Nxt) and then Cabs (Pn) <= Cabs (Pz) then
            Z := Nxt;
         end if;
      end loop;
      return Z;
   end Refine;

   procedure Snap_Real
     (C : Real_Array; Z : in out Complex_Array; Flags : in out Real_Array)
   is
      Ratio, Rk, Rj, Base : Complex;
      Done                : Boolean;
      Best                : Integer;
      Best_Dist, Dist     : Real;
      Z0                  : constant Natural := Z'First;
      F0                  : constant Natural := Flags'First;
   begin
      for K in 0 .. Z'Length - 1 loop
         if Z (Z0 + K).Im /= 0.0 then
            Newton_Ratio (C, (Z (Z0 + K).Re, 0.0), Ratio, Done);
            if Done then
               Z (Z0 + K) := (Z (Z0 + K).Re, 0.0);
            end if;
         end if;
         Flags (F0 + K) := 0.0;
      end loop;
      for K in 0 .. Z'Length - 1 loop
         if Z (Z0 + K).Im > 0.0 and then Flags (F0 + K) = 0.0 then
            Best := -1;
            Best_Dist := 0.0;
            for J in 0 .. Z'Length - 1 loop
               if Z (Z0 + J).Im < 0.0 and then Flags (F0 + J) = 0.0 then
                  Dist := Cabs (Sub (Z (Z0 + J), Conj (Z (Z0 + K))));
                  if Best < 0 or else Dist < Best_Dist then
                     Best := J;
                     Best_Dist := Dist;
                  end if;
               end if;
            end loop;
            if Best >= 0 then
               Newton_Ratio (C, Z (Z0 + K), Rk, Done);
               Newton_Ratio (C, Z (Z0 + Best), Rj, Done);
               Base :=
                 (if Cabs (Rk) <= Cabs (Rj)
                  then Z (Z0 + K)
                  else Conj (Z (Z0 + Best)));
               Z (Z0 + K) := Base;
               Z (Z0 + Best) := Conj (Base);
               Flags (F0 + K) := 1.0;
               Flags (F0 + Best) := 1.0;
            end if;
         end if;
      end loop;
   end Snap_Real;

   procedure Start_Values
     (C    : Real_Array;
      Z    : in out Complex_Array;
      Lnv  : in out Real_Array;
      Hull : in out Real_Array)
   is
      M                          : constant Natural := C'Length - 1;
      Count                      : constant Natural :=
        Upper_Hull (C, Lnv, Hull);
      Offset                     : constant Real := 0.7;
      Pos                        : Natural := 0;
      K0, K1, U                  : Natural;
      Slope, R, Frac, Shift, Ang : Real;
   begin
      for H in 1 .. Count - 1 loop
         K0 := Hull_Index (Hull (Hull'First + H - 1), C'Length);
         K1 := Hull_Index (Hull (Hull'First + H), C'Length);
         U := K1 - K0;
         Slope := (Lnv (Lnv'First + K0) - Lnv (Lnv'First + K1)) / Real (U);
         R := Math.Exp (Slope);
         for J in 0 .. U - 1 loop
            Frac := Real (J) / Real (U);
            Shift := Real (K0) / Real (M);
            Ang := 2.0 * Ada.Numerics.Pi * (Frac + Shift * 0.5) + Offset;
            Z (Z'First + Pos) := (R * Math.Cos (Ang), R * Math.Sin (Ang));
            Pos := Pos + 1;
         end loop;
      end loop;
   end Start_Values;

   procedure Sweeps
     (C        : Real_Array;
      Z        : in out Complex_Array;
      Flags    : in out Real_Array;
      Max_Iter : Interfaces.Unsigned_32;
      Result   : out Outcome)
   is
      Worst          : Real;
      All_Done, Done : Boolean;
      Nk, P, Dp      : Complex;
      B              : Real;
      Evals          : Interfaces.Unsigned_64;
   begin
      Flags := [others => 0.0];
      Worst := 0.0;
      for It in 0 .. Max_Iter loop
         All_Done := True;
         Worst := 0.0;
         for K in 0 .. Z'Length - 1 loop
            if Flags (Flags'First + K) = 0.0 then
               Newton_Ratio (C, Z (Z'First + K), Nk, Done);
               if Done then
                  Flags (Flags'First + K) := 1.0;
               else
                  All_Done := False;
                  Horner (C, False, Z (Z'First + K), P, Dp, B);
                  Worst := Real'Max (Worst, Cabs (P));
                  if It < Max_Iter then
                     Aberth_Step (Z, Z'First + K, Nk);
                  end if;
               end if;
            end if;
         end loop;
         if All_Done then
            Result := (Ok, (others => <>), It);
            return;
         end if;
      end loop;
      Evals :=
        Interfaces.Unsigned_64'Min
          (Interfaces.Unsigned_64 (Max_Iter)
           * Interfaces.Unsigned_64 (Z'Length),
           Interfaces.Unsigned_64 (Interfaces.Unsigned_32'Last));
      Result :=
        Fail
          (Error_Info'
             (Iteration_Limit,
              Worst,
              0.0,
              0.0,
              Max_Iter,
              Interfaces.Unsigned_32 (Evals)));
   end Sweeps;

   function Upper_Hull
     (C : Real_Array; Lnv, Hull : in out Real_Array) return Natural
   is
      Count                  : Natural := 0;
      I0, I1                 : Natural;
      X0, Y0, X1, Y1, X2, Y2 : Real;
   begin
      for I in 0 .. C'Length - 1 loop
         if C (C'First + I) /= 0.0 then
            Lnv (Lnv'First + I) := Math.Log (abs C (C'First + I));
            while Count >= 2 loop
               I0 := Hull_Index (Hull (Hull'First + Count - 2), C'Length);
               I1 := Hull_Index (Hull (Hull'First + Count - 1), C'Length);
               X0 := Real (I0);
               Y0 := Lnv (Lnv'First + I0);
               X1 := Real (I1);
               Y1 := Lnv (Lnv'First + I1);
               X2 := Real (I);
               Y2 := Lnv (Lnv'First + I);
               exit when (X1 - X0) * (Y2 - Y0) - (Y1 - Y0) * (X2 - X0) < 0.0;
               Count := Count - 1;
            end loop;
            Hull (Hull'First + Count) := Real (I);
            Count := Count + 1;
         end if;
      end loop;
      return Count;
   end Upper_Hull;
end Ricemath_Roots.Generic_Polynomial;
