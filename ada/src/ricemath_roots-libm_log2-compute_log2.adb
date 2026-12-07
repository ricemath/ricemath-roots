--  ====================================================
--  Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
--
--  Developed at SunSoft, a Sun Microsystems, Inc. business.
--  Permission to use, copy, modify, and distribute this
--  software is freely granted, provided that this notice
--  is preserved.
--  ====================================================
--  ====================================================
--  Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
--
--  Developed at SunPro, a Sun Microsystems, Inc. business.
--  Permission to use, copy, modify, and distribute this
--  software is freely granted, provided that this notice
--  is preserved.
--  ====================================================
separate (Ricemath_Roots.Libm_Log2)
function Compute_Log2 (X : IEEE_Float_64) return IEEE_Float_64 is
   Ivln2hi : constant IEEE_Float_64 := Value (16#3FF7_1547_6520_0000#);
   Ivln2lo : constant IEEE_Float_64 := Value (16#3DE7_05FC_2EEF_A200#);
   Lg1     : constant IEEE_Float_64 := Value (16#3FE5_5555_5555_5593#);
   Lg2     : constant IEEE_Float_64 := Value (16#3FD9_9999_9997_FA04#);
   Lg3     : constant IEEE_Float_64 := Value (16#3FD2_4924_9422_9359#);
   Lg4     : constant IEEE_Float_64 := Value (16#3FCC_71C5_1D8E_78AF#);
   Lg5     : constant IEEE_Float_64 := Value (16#3FC7_4664_96CB_03DE#);
   Lg6     : constant IEEE_Float_64 := Value (16#3FC3_9A09_D078_C69F#);
   Lg7     : constant IEEE_Float_64 := Value (16#3FC2_F112_DF3E_5244#);
   X1p54   : constant IEEE_Float_64 := Value (16#4350_0000_0000_0000#);
   Ui      : Unsigned_64 := Bits (X);
   Hx      : Unsigned_32 := Unsigned_32 (Shift_Right (Ui, 32));
   K       : Integer := 0;
   Xr      : IEEE_Float_64 := X;
begin
   if Hx < 16#0010_0000# then
      K := K - 54;
      Xr := Xr * X1p54;
      Ui := Bits (Xr);
      Hx := Unsigned_32 (Shift_Right (Ui, 32));
   end if;
   Hx := Hx + (16#3FF0_0000# - 16#3FE6_A09E#);
   K := K + Integer (Shift_Right (Hx, 20)) - 16#3FF#;
   Hx := (Hx and 16#000F_FFFF#) + 16#3FE6_A09E#;
   Xr :=
     Value (Shift_Left (Unsigned_64 (Hx), 32) or (Ui and 16#FFFF_FFFF#));
   declare
      F      : constant IEEE_Float_64 := Xr - 1.0;
      Hfsq   : constant IEEE_Float_64 := 0.5 * F * F;
      S      : constant IEEE_Float_64 := F / (2.0 + F);
      Z      : constant IEEE_Float_64 := S * S;
      W      : constant IEEE_Float_64 := Z * Z;
      T1     : constant IEEE_Float_64 := W * (Lg2 + W * (Lg4 + W * Lg6));
      T2     : constant IEEE_Float_64 :=
        Z * (Lg1 + W * (Lg3 + W * (Lg5 + W * Lg7)));
      R      : constant IEEE_Float_64 := T2 + T1;
      Hi     : constant IEEE_Float_64 :=
        Value (Bits (F - Hfsq) and 16#FFFF_FFFF_0000_0000#);
      Lo     : constant IEEE_Float_64 := F - Hi - Hfsq + S * (Hfsq + R);
      Val_Hi : IEEE_Float_64 := Hi * Ivln2hi;
      Val_Lo : IEEE_Float_64 := (Lo + Hi) * Ivln2lo + Lo * Ivln2hi;
      Y      : constant IEEE_Float_64 := IEEE_Float_64 (K);
      W2     : constant IEEE_Float_64 := Y + Val_Hi;
   begin
      Val_Lo := Val_Lo + ((Y - W2) + Val_Hi);
      Val_Hi := W2;
      return Val_Lo + Val_Hi;
   end;
end Compute_Log2;
