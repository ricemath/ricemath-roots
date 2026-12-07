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
function Compute_Log2f (X : IEEE_Float_32) return IEEE_Float_32 is
   Ivln2hi : constant IEEE_Float_32 := Value (16#3FB8_B000#);
   Ivln2lo : constant IEEE_Float_32 := Value (16#B938_9AD4#);
   Lg1     : constant IEEE_Float_32 := Value (16#3F2A_AAAA#);
   Lg2     : constant IEEE_Float_32 := Value (16#3ECC_CE13#);
   Lg3     : constant IEEE_Float_32 := Value (16#3E91_E9EE#);
   Lg4     : constant IEEE_Float_32 := Value (16#3E78_9E26#);
   X1p25   : constant IEEE_Float_32 := Value (16#4C00_0000#);
   Ix      : Unsigned_32 := Bits (X);
   K       : Integer := 0;
   Xr      : IEEE_Float_32 := X;
begin
   if Ix < 16#0080_0000# then
      K := K - 25;
      Xr := Xr * X1p25;
      Ix := Bits (Xr);
   end if;
   Ix := Ix + (16#3F80_0000# - 16#3F35_04F3#);
   K := K + Integer (Shift_Right (Ix, 23)) - 16#7F#;
   Ix := (Ix and 16#007F_FFFF#) + 16#3F35_04F3#;
   Xr := Value (Ix);
   declare
      F    : constant IEEE_Float_32 := Xr - 1.0;
      S    : constant IEEE_Float_32 := F / (2.0 + F);
      Z    : constant IEEE_Float_32 := S * S;
      W    : constant IEEE_Float_32 := Z * Z;
      T1   : constant IEEE_Float_32 := W * (Lg2 + W * Lg4);
      T2   : constant IEEE_Float_32 := Z * (Lg1 + W * Lg3);
      R    : constant IEEE_Float_32 := T2 + T1;
      Hfsq : constant IEEE_Float_32 := 0.5 * F * F;
      Hi   : constant IEEE_Float_32 :=
        Value (Bits (F - Hfsq) and 16#FFFF_F000#);
      Lo   : constant IEEE_Float_32 := F - Hi - Hfsq + S * (Hfsq + R);
   begin
      return
        (Lo + Hi)
        * Ivln2lo
        + Lo * Ivln2hi
        + Hi * Ivln2hi
        + IEEE_Float_32 (K);
   end;
end Compute_Log2f;
