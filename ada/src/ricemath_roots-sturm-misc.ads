private package Ricemath_Roots.Sturm.Misc
  with SPARK_Mode => Off
is
   procedure Has_Multiple_Root (C : Coefficients; Result : out Outcome);

   procedure Real_Roots
     (C : Coefficients; Roots : out Refined_Array; Result : out Outcome);

   procedure Root_Bound (C : Coefficients; Result : out Outcome);

   function Sign_Changes (C : Coefficients) return Natural;

   procedure Square_Free_Part
     (C : Coefficients; Output : out Int128_Array; Result : out Outcome);

   procedure Sturm_Sequence
     (C : Coefficients; Seq : out Sequence; Result : out Outcome);
end Ricemath_Roots.Sturm.Misc;
