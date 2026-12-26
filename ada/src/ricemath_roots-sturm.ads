package Ricemath_Roots.Sturm with SPARK_Mode => Off is
   --  Exact count and isolation of the real roots of a polynomial with
   --  integer coefficients (constant term first, degree at most 30). A native
   --  port of the Rust module sturm. Integers of the exact arithmetic have 128
   --  bits; an operation that does not fit gives the status Overflow and no
   --  wrong number. Intervals are (Lo, Hi]; a root exactly at a dyadic end is
   --  the point interval (x, x). The unit of x is the unit of the roots.
   Max_Degree : constant := 30;
   type Int128 is range -2 ** 127 .. 2 ** 127 - 1;
   type Coefficients is array (Natural range <>) of Long_Long_Integer;
   type Int128_Array is array (Natural range <>) of Int128;
   subtype Index is Natural range 0 .. Max_Degree;
   type Poly is array (Index) of Int128;
   type Sequence is array (Index) of Poly;
   type Interval is record
      Lo, Hi : Long_Float;
   end record;
   type Interval_Array is array (Natural range <>) of Interval;
   --  A refined root and the width of the final bracket (0 for exact).
   type Refined_Root is record
      Root, Width : Long_Float;
   end record;
   type Refined_Array is array (Natural range <>) of Refined_Root;
   type Result_Status is (Ok, Invalid_Input, Overflow);
   type Reason_Kind is
     (None,
      Empty_Polynomial,
      Zero_Polynomial,
      Degree_Above_30,
      Zero_Denominator,
      Lengths_Differ,
      A_Not_Below_B,
      Output_Too_Short,
      Bad_Tolerance,
      Bad_Interval,
      No_Sign_Change,
      Refinement_Failed);
   function Text (R : Reason_Kind) return String
   is (case R is
         when None             => "",
         when Empty_Polynomial => "empty polynomial",
         when Zero_Polynomial  => "zero polynomial",
         when Degree_Above_30  => "degree above 30",
         when Zero_Denominator => "zero denominator",
         when Lengths_Differ   =>
           "numerator and denominator lengths differ",
         when A_Not_Below_B    => "a >= b",
         when Output_Too_Short => "output too short",
         when Bad_Tolerance    => "tolerance is NaN or negative",
         when Bad_Interval     => "interval with lo > hi",
         when No_Sign_Change   => "interval has no sign change",
         when Refinement_Failed => "refinement failed");
   --  Count: a count, a degree or the number of items written. Flag and Value
   --  are for Has_Multiple_Root and Root_Bound.
   type Outcome is record
      Status : Result_Status := Ok;
      Reason : Reason_Kind := None;
      Count  : Natural := 0;
      Flag   : Boolean := False;
      Value  : Long_Float := 0.0;
   end record;
   --  Square-free part: primitive coefficients, sign of the lead kept, into
   --  Output (at least C'Length entries). Count is its degree.
   procedure Square_Free_Part
     (C : Coefficients; Output : out Int128_Array; Result : out Outcome);
   procedure Has_Multiple_Root (C : Coefficients; Result : out Outcome);
   --  Members of the Sturm sequence; Count is their number.
   procedure Sturm_Sequence
     (C : Coefficients; Seq : out Sequence; Result : out Outcome);
   procedure Count_Real_Roots (C : Coefficients; Result : out Outcome);
   procedure Count_Real_Roots_Rational
     (Num, Den : Coefficients; Result : out Outcome);
   --  Roots in (a, b], a = A_Num / A_Den and b = B_Num / B_Den.
   procedure Count_Real_Roots_In
     (C                              : Coefficients;
      A_Num, A_Den, B_Num, B_Den     : Long_Long_Integer;
      Result                         : out Outcome);
   procedure Count_Real_Roots_In_Rational
     (Num, Den                       : Coefficients;
      A_Num, A_Den, B_Num, B_Den     : Long_Long_Integer;
      Result                         : out Outcome);
   procedure Count_Positive_Roots (C : Coefficients; Result : out Outcome);
   procedure Count_Negative_Roots (C : Coefficients; Result : out Outcome);
   --  Sign changes of the coefficients, zeros skipped (Descartes).
   function Sign_Changes (C : Coefficients) return Natural;
   --  Value: B with |x| < B for every root x (1 + max |c_k / c_n|).
   procedure Root_Bound (C : Coefficients; Result : out Outcome);
   --  One interval for each distinct real root, rising. Count: how many.
   procedure Isolate_Real_Roots
     (C : Coefficients; Intervals : out Interval_Array; Result : out Outcome);
   --  Refine each interval with Brent on the square-free part. Tolerance is
   --  the absolute tolerance of x (0 or more); the relative one is 2 epsilon.
   procedure Refine_Real_Roots
     (C         : Coefficients;
      Intervals : Interval_Array;
      Tolerance : Long_Float;
      Roots     : out Refined_Array;
      Result    : out Outcome);
   procedure Real_Roots
     (C : Coefficients; Roots : out Refined_Array; Result : out Outcome);
end Ricemath_Roots.Sturm;
