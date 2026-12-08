with Interfaces;

package Ricemath_Roots.Libm_Log2
  with SPARK_Mode => Off
is
   --  Ports of libm 0.2.16 log2 so that Brent takes the Rust decisions.
   function Log2
     (X : Interfaces.IEEE_Float_64) return Interfaces.IEEE_Float_64;
   function Log2f
     (X : Interfaces.IEEE_Float_32) return Interfaces.IEEE_Float_32;
end Ricemath_Roots.Libm_Log2;
