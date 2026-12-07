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
with Ada.Unchecked_Conversion;

package body Ricemath_Roots.Libm_Log2
  with SPARK_Mode => Off
is
   --  Bit access to floating-point values.
   use Interfaces;
   function Bits is new Ada.Unchecked_Conversion (IEEE_Float_64, Unsigned_64);
   function Value is new Ada.Unchecked_Conversion (Unsigned_64, IEEE_Float_64);
   function Bits is new Ada.Unchecked_Conversion (IEEE_Float_32, Unsigned_32);
   function Value is new Ada.Unchecked_Conversion (Unsigned_32, IEEE_Float_32);

   --  Log2 follows src/math/log2.rs (origin FreeBSD e_log2.c) of libm 0.2.16.
   package Binary64 is
      function Compute (X : IEEE_Float_64) return IEEE_Float_64;
   end Binary64;
   package body Binary64 is
      function Compute (X : IEEE_Float_64) return IEEE_Float_64 is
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
      end Compute;
   end Binary64;

   --  Log2f follows src/math/log2f.rs (FreeBSD e_log2f.c); 32-bit arithmetic.
   package Binary32 is
      function Compute (X : IEEE_Float_32) return IEEE_Float_32;
   end Binary32;
   package body Binary32 is
      function Compute (X : IEEE_Float_32) return IEEE_Float_32 is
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
      end Compute;
   end Binary32;

   function Log2 (X : IEEE_Float_64) return IEEE_Float_64 is
      Ui : constant Unsigned_64 := Bits (X);
      Hx : constant Unsigned_32 := Unsigned_32 (Shift_Right (Ui, 32));
   begin
      return
        (if Shift_Left (Ui, 1) = 0
         then Value (16#FFF0_0000_0000_0000#)
         elsif Hx >= 16#8000_0000#
         then Value (16#FFF8_0000_0000_0000#)
         elsif Hx >= 16#7FF0_0000#
         then X
         elsif Hx = 16#3FF0_0000# and then Shift_Left (Ui, 32) = 0
         then 0.0
         else Binary64.Compute (X));
   end Log2;
   function Log2f (X : IEEE_Float_32) return IEEE_Float_32 is
      Ix : constant Unsigned_32 := Bits (X);
   begin
      return
        (if Shift_Left (Ix, 1) = 0
         then Value (16#FF80_0000#)
         elsif Ix >= 16#8000_0000#
         then Value (16#FFC0_0000#)
         elsif Ix >= 16#7F80_0000#
         then X
         elsif Ix = 16#3F80_0000#
         then 0.0
         else Binary32.Compute (X));
   end Log2f;
end Ricemath_Roots.Libm_Log2;
