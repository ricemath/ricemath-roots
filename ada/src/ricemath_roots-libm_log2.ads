with Interfaces;

package Ricemath_Roots.Libm_Log2 with SPARK_Mode => Off is
   --  The code works on the bits of NaN and infinities.
   --  Ports of the base 2 logarithm of the crate libm 0.2.16, so that
   --  Brent takes the same decisions as the Rust code.
   function Log2 (X : Interfaces.IEEE_Float_64) return Interfaces.IEEE_Float_64;
   function Log2f (X : Interfaces.IEEE_Float_32) return Interfaces.IEEE_Float_32;
end Ricemath_Roots.Libm_Log2;
