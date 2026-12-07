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
   function Compute_Log2 (X : IEEE_Float_64) return IEEE_Float_64;
   function Compute_Log2 (X : IEEE_Float_64) return IEEE_Float_64 is separate;

   --  Log2f follows src/math/log2f.rs (FreeBSD e_log2f.c); 32-bit arithmetic.
   function Compute_Log2f (X : IEEE_Float_32) return IEEE_Float_32;
   function Compute_Log2f (X : IEEE_Float_32) return IEEE_Float_32 is separate;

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
         else Compute_Log2 (X));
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
         else Compute_Log2f (X));
   end Log2f;
end Ricemath_Roots.Libm_Log2;
