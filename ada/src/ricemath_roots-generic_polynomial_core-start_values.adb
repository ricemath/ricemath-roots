separate (Ricemath_Roots.Generic_Polynomial_Core)
procedure Start_Values
  (C    : Real_Array;
   Z    : in out Complex_Array;
   Lnv  : in out Real_Array;
   Hull : in out Real_Array)
is
   M                          : constant Natural := C'Length - 1;
   Count                      : constant Natural := Upper_Hull (C, Lnv, Hull);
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
