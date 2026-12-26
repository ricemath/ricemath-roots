with Ricemath_Roots.Sturm.Types;

private package Ricemath_Roots.Sturm.Iso
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   procedure Iso_Step
     (Seq       : Sequence;
      Size      : Positive;
      F         : Frame;
      Stack     : in out Frame_Stack;
      Top       : in out Natural;
      Intervals : in out Interval_Array;
      N         : in out Natural;
      Ctx       : in out Context);

   procedure Isolate
     (C : Coefficients; Intervals : out Interval_Array; Result : out Outcome);
end Ricemath_Roots.Sturm.Iso;
