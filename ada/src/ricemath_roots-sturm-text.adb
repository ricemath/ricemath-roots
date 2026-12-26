separate (Ricemath_Roots.Sturm)
function Text (R : Reason_Kind) return String is
begin
   return (case R is
         when None              => "",
         when Empty_Polynomial  => "empty polynomial",
         when Zero_Polynomial   => "zero polynomial",
         when Degree_Above_30   => "degree above 30",
         when Zero_Denominator  => "zero denominator",
         when Lengths_Differ    => "numerator and denominator lengths differ",
         when A_Not_Below_B     => "a >= b",
         when Output_Too_Short  => "output too short",
         when Bad_Tolerance     => "tolerance is NaN or negative",
         when Bad_Interval      => "interval with lo > hi",
         when No_Sign_Change    => "interval has no sign change",
         when Refinement_Failed => "refinement failed");
end Text;
