with Ricemath_Roots.Generic_Polynomial;
with Ricemath_Roots.Long_Float_Roots;
--  SPARK_Mode => Off is inherited from the generic for free float inputs.

package Ricemath_Roots.Long_Float_Polynomial is new
  Ricemath_Roots.Generic_Polynomial
    (Long_Float,
     Ricemath_Roots.Long_Float_Roots);
