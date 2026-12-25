with Ricemath_Roots.Float_Roots;
with Ricemath_Roots.Generic_Polynomial;
--  SPARK_Mode => Off is inherited from the generic for free float inputs.

package Ricemath_Roots.Float_Polynomial is new
  Ricemath_Roots.Generic_Polynomial (Float, Ricemath_Roots.Float_Roots);
