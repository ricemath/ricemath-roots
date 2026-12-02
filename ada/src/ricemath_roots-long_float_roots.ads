pragma SPARK_Mode (Off);
with Ricemath_Roots.Generic_Roots;
--  Instance accepts free floating inputs, including NaN and infinities.
package Ricemath_Roots.Long_Float_Roots is new
  Ricemath_Roots.Generic_Roots (Long_Float);
