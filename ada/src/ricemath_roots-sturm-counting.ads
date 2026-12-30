private package Ricemath_Roots.Sturm.Counting
  with SPARK_Mode => Off
is
   procedure Count_Negative_Roots (C : Coefficients; Result : out Outcome);

   procedure Count_Positive_Roots (C : Coefficients; Result : out Outcome);

   procedure Count_Real_Roots (C : Coefficients; Result : out Outcome);

   procedure Count_Real_Roots_In
     (C                          : Coefficients;
      A_Num, A_Den, B_Num, B_Den : Long_Long_Integer;
      Result                     : out Outcome);

   procedure Count_Real_Roots_In_Rational
     (Num, Den                   : Coefficients;
      A_Num, A_Den, B_Num, B_Den : Long_Long_Integer;
      Result                     : out Outcome);

   procedure Count_Real_Roots_Rational
     (Num, Den : Coefficients; Result : out Outcome);
end Ricemath_Roots.Sturm.Counting;
