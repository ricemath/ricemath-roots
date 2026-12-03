with Ada.Numerics.Long_Elementary_Functions;
package body Catalog with SPARK_Mode => Off is
   subtype Wide is Long_Float;
   --  Ada Exp, ** and Sin may differ from libm in the last bit. Route
   --  tolerances (halfwidth at least 64 ulp of the function scale) cover
   --  this; route P compares with the Ada function itself.
   use Ada.Numerics.Long_Elementary_Functions;
   function Aps02_Sum (X : Wide; K : Positive) return Wide;
   function Chandrupatla (K : Family_Name; X : Wide) return Wide;
   function Pow (X, N : Wide) return Wide is
     (if N = Wide'Truncation (N) then X ** Integer (N) else X ** N);
   function Aps13_Y (X : Wide) return Wide is
     (if X = 0.0 then Wide'Last else 1.0 / (X * X));
   function Aps15_Cut (N : Wide) return Wide is
     (2.0 * 1.0e-3 / (1.0 + N));
   function Original (K : Family_Name; X : Wide) return Wide is
     (case K is
         when F1 => X * (X - 1.0), when F2 => X * X - 1.0,
         when F3 => X * (X - 1.0) * (X - 2.0) * (X - 3.0),
         when F4 => (if X > 1.0 then 1.0 + 0.1 * X
                     elsif X < 1.0 then -1.0 + 0.1 * X else 0.0),
         when F5 => (if X = 1.0 then 0.0 else 1.0 / (1.0 - X)),
         when others => raise Program_Error);
   function Aps02_Sum (X : Wide; K : Positive) return Wide is
      S : Wide := 0.0;
   begin for I in 1 .. 20 loop
         declare
            D : constant Wide := X - Wide (I * I);
            V : Wide := D;
         begin for J in 2 .. K loop
               V := V * D;
         end loop;
            S := S + Wide ((2 * I - 5) * (2 * I - 5)) / V;
         end;
   end loop;
      return S;
   end Aps02_Sum;
   function Chandrupatla (K : Family_Name; X : Wide) return Wide is
      D : constant Wide := X - 3.0; E : constant Wide := Exp (-X);
      Xi : constant Wide := 0.61489;
   begin return (case K is
         when Fun1 => X * X * X - 2.0 * X - 5.0,
         when Fun2 => 1.0 - 1.0 / (X * X), when Fun3 => D * D * D,
         when Fun4 => 6.0 * Pow (X - 2.0, 5.0),
         when Fun5 => Pow (X, 9.0), when Fun6 => Pow (X, 19.0),
         when Fun7 => (if abs X < 3.8e-4 then 0.0
                       else X * Exp (-1.0 / (X * X))),
         when Fun8 => -(3062.0 * (1.0 - Xi) * E) /
           (Xi + (1.0 - Xi) * E) - 1013.0 + 1628.0 / X,
         when Fun9 => Exp (X) - 2.0 - 0.01 / (X * X) +
           0.000002 / (X * X * X), when others => raise Program_Error);
   end Chandrupatla;
   function Derivative (P : Problem; X : Wide; Second : Boolean;
                        Has : out Boolean) return Wide;
   function D1 (P : Problem; X : Wide; Has : out Boolean) return Wide is
   begin return Derivative (P, X, False, Has); end D1;
   function D2 (P : Problem; X : Wide; Has : out Boolean) return Wide is
   begin return Derivative (P, X, True, Has); end D2;
   function Derivative (P : Problem; X : Wide; Second : Boolean;
                        Has : out Boolean) return Wide is
      N : constant Wide := P.Params (1);
      M : constant Wide := P.Params (2);
      Y : constant Wide := Aps13_Y (X);
      K : constant Wide := (N + 1.0) / 2.0 * 1000.0;
   begin Has := P.Family in F1 .. F3 | Aps01 .. Aps15;
      return (case P.Family is
         when F1 => (if Second then 2.0 else 2.0 * X - 1.0),
         when F2 => (if Second then 2.0 else 2.0 * X),
         when F3 => (if Second then (12.0 * X - 36.0) * X + 22.0
                     else ((4.0 * X - 18.0) * X + 22.0) * X - 6.0),
         when Aps01 => (if Second then -Sin (X) else Cos (X) - 0.5),
         when Aps02 => (if Second then -24.0 * Aps02_Sum (X, 5)
                       else 6.0 * Aps02_Sum (X, 4)),
         when Aps03 => (if Second then N * M * (2.0 + M * X) * Exp (M * X)
                       else N * (1.0 + M * X) * Exp (M * X)),
         when Aps04 => (if Second then N * (N - 1.0) * Pow (X, N - 2.0)
                       else N * Pow (X, N - 1.0)),
         when Aps05 => (if Second then -Sin (X) else Cos (X)),
         when Aps06 => (if Second then -2.0 * N * N * Exp (-N * X)
                       else 2.0 * Exp (-N) + 2.0 * N * Exp (-N * X)),
         when Aps07 => (if Second then -2.0 * N * N else
                       (1.0 + (1.0 - N) * (1.0 - N)) +
                         2.0 * N * (1.0 - N * X)),
         when Aps08 => (if Second then
                       2.0 - N * (N - 1.0) * Pow (1.0 - X, N - 2.0)
                       else 2.0 * X + N * Pow (1.0 - X, N - 1.0)),
         when Aps09 => (if Second then
                       -12.0 * N * N * (1.0 - N * X) * (1.0 - N * X)
                       else (1.0 + Pow (1.0 - N, 4.0)) +
                         4.0 * N * Pow (1.0 - N * X, 3.0)),
         when Aps10 => (if Second then
                       Exp (-N * X) * (N * N * (X - 1.0) - 2.0 * N) +
                         N * (N - 1.0) * Pow (X, N - 2.0)
                       else Exp (-N * X) * (1.0 - N * (X - 1.0)) +
                         N * Pow (X, N - 1.0)),
         when Aps11 => (if Second then -2.0 / ((N - 1.0) * X * X * X)
                       else 1.0 / ((N - 1.0) * X * X)),
         when Aps12 => (if Second then
                       (1.0 / N) * (1.0 / N - 1.0) * Pow (X, 1.0 / N - 2.0)
                       else (1.0 / N) * Pow (X, 1.0 / N - 1.0)),
         when Aps13 => (if Y > Log (Wide'Last) then 0.0
                       elsif Second then
                       2.0 * (2.0 - X * X) / Pow (X, 5.0) / Exp (Y)
                       else (1.0 + 2.0 * Y) / Exp (Y)),
         when Aps14 => (if X <= 0.0 then 0.0
                       elsif Second then -N / 20.0 * Sin (X)
                       else N / 20.0 * (1.0 / 1.5 + Cos (X))),
         when Aps15 => (if X < 0.0 or else X > Aps15_Cut (N) then 0.0
                       elsif Second then K * K * Exp (K * X)
                       else K * Exp (K * X)), when others => 0.0);
   end Derivative;
   function F (P : Problem; X : Wide) return Wide is
      N : constant Wide := P.Params (1);
      Y : constant Wide := Aps13_Y (X);
   begin return (case P.Family is
         when F1 .. F5 => Original (P.Family, X),
         when Fun1 .. Fun9 => Chandrupatla (P.Family, X),
         when Aps01 => Sin (X) - X / 2.0,
         when Aps02 => -2.0 * Aps02_Sum (X, 3),
         when Aps03 => N * X * Exp (P.Params (2) * X),
         when Aps04 => Pow (X, N) - P.Params (2),
         when Aps05 => Sin (X) - 0.5,
         when Aps06 => 2.0 * X * Exp (-N) - 2.0 * Exp (-N * X) + 1.0,
         when Aps07 => (1.0 + (1.0 - N) * (1.0 - N)) * X -
           (1.0 - N * X) * (1.0 - N * X),
         when Aps08 => X * X - Pow (1.0 - X, N),
         when Aps09 => (1.0 + Pow (1.0 - N, 4.0)) * X - Pow (1.0 - N * X, 4.0),
         when Aps10 => Exp (-N * X) * (X - 1.0) + Pow (X, N),
         when Aps11 => (N * X - 1.0) / ((N - 1.0) * X),
         when Aps12 => Pow (X, 1.0 / N) - Pow (N, 1.0 / N),
         when Aps13 => (if Y > Log (Wide'Last) then 0.0
                       else X / Exp (Y)),
         when Aps14 => (if X <= 0.0 then -N / 20.0
                       else N / 20.0 * (X / 1.5 + Sin (X) - 1.0)),
         when Aps15 => (if X < 0.0 then -0.859
                       elsif X > Aps15_Cut (N) then Ada.Numerics.e - 1.859
                       else Exp ((N + 1.0) * X / 2.0 * 1000.0) - 1.859));
   end F;
   function Known (Family : String) return Boolean is
      K : constant Family_Name := Family_Name'Value (Family);
   begin return K'Valid;
   exception
      when Constraint_Error => return False;
   end Known;
end Catalog;
