with Ricemath_Roots.Sturm.Counting;
with Ricemath_Roots.Sturm.Iso;
with Ricemath_Roots.Sturm.Misc;
with Ricemath_Roots.Sturm.Refine;

package body Ricemath_Roots.Sturm
  with SPARK_Mode => Off
is
   package Cnt renames Ricemath_Roots.Sturm.Counting;
   package Isn renames Ricemath_Roots.Sturm.Iso;
   package Msc renames Ricemath_Roots.Sturm.Misc;
   package Ref renames Ricemath_Roots.Sturm.Refine;
   --  Each public subprogram calls the child package that holds its code.
   procedure Count_Negative_Roots (C : Coefficients; Result : out Outcome)
   is
   begin
      Cnt.Count_Negative_Roots (C, Result);
   end Count_Negative_Roots;

   procedure Count_Positive_Roots (C : Coefficients; Result : out Outcome)
   is
   begin
      Cnt.Count_Positive_Roots (C, Result);
   end Count_Positive_Roots;

   procedure Count_Real_Roots (C : Coefficients; Result : out Outcome)
   is
   begin
      Cnt.Count_Real_Roots (C, Result);
   end Count_Real_Roots;

   procedure Count_Real_Roots_In
     (C                          : Coefficients;
      A_Num, A_Den, B_Num, B_Den : Long_Long_Integer;
      Result                     : out Outcome)
   is
   begin
      Cnt.Count_Real_Roots_In (C, A_Num, A_Den, B_Num, B_Den, Result);
   end Count_Real_Roots_In;

   procedure Count_Real_Roots_In_Rational
     (Num, Den                   : Coefficients;
      A_Num, A_Den, B_Num, B_Den : Long_Long_Integer;
      Result                     : out Outcome)
   is
   begin
      Cnt.Count_Real_Roots_In_Rational
        (Num, Den, A_Num, A_Den, B_Num, B_Den, Result);
   end Count_Real_Roots_In_Rational;

   procedure Count_Real_Roots_Rational
     (Num, Den : Coefficients; Result : out Outcome)
   is
   begin
      Cnt.Count_Real_Roots_Rational (Num, Den, Result);
   end Count_Real_Roots_Rational;

   procedure Has_Multiple_Root (C : Coefficients; Result : out Outcome)
   is
   begin
      Msc.Has_Multiple_Root (C, Result);
   end Has_Multiple_Root;

   procedure Isolate_Real_Roots
     (C : Coefficients; Intervals : out Interval_Array; Result : out Outcome)
   is
   begin
      Isn.Isolate (C, Intervals, Result);
   end Isolate_Real_Roots;

   procedure Real_Roots
     (C : Coefficients; Roots : out Refined_Array; Result : out Outcome)
   is
   begin
      Msc.Real_Roots (C, Roots, Result);
   end Real_Roots;

   procedure Refine_Real_Roots
     (C         : Coefficients;
      Intervals : Interval_Array;
      Tolerance : Long_Float;
      Roots     : out Refined_Array;
      Result    : out Outcome)
   is
   begin
      Ref.Refine (C, Intervals, Tolerance, Roots, Result);
   end Refine_Real_Roots;

   procedure Root_Bound (C : Coefficients; Result : out Outcome)
   is
   begin
      Msc.Root_Bound (C, Result);
   end Root_Bound;

   function Sign_Changes (C : Coefficients) return Natural
   is (Msc.Sign_Changes (C));

   procedure Square_Free_Part
     (C : Coefficients; Output : out Int128_Array; Result : out Outcome)
   is
   begin
      Msc.Square_Free_Part (C, Output, Result);
   end Square_Free_Part;

   procedure Sturm_Sequence
     (C : Coefficients; Seq : out Sequence; Result : out Outcome)
   is
   begin
      Msc.Sturm_Sequence (C, Seq, Result);
   end Sturm_Sequence;

   function Text (R : Reason_Kind) return String is separate;
end Ricemath_Roots.Sturm;