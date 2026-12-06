package Ricemath_Roots
  with SPARK_Mode => On
is
   --  Enumerations and texts require no floating-point arithmetic.
   Version : constant String := "0.1.0";
   --  Positions plus one match RM_ROOTS_STOP_* in the C API.
   type Stop_Reason is (Exact_Zero, Tolerance, No_Progress);
   type Status_Kind is
     (Ok, No_Sign_Change, Non_Finite_Value, Invalid_Input, Iteration_Limit);
   type Invalid_Reason is
     (Bad_Xtol,
      Bad_Rtol,
      Bad_Max_Iter,
      Bad_Factor,
      Bad_Expansion,
      Bad_Start,
      Bad_Bracket);
   function Text (R : Invalid_Reason) return String
   is (case R is
         when Bad_Xtol      => "xtol must be finite and at least 0",
         when Bad_Rtol      => "rtol must be finite and at least 0",
         when Bad_Max_Iter  => "max_iter must be at least 1",
         when Bad_Factor    => "factor must be finite and greater than one",
         when Bad_Expansion => "the expanded bracket ends must be finite",
         when Bad_Start     => "x0 must be finite and inside the bracket",
         when Bad_Bracket   => "the bracket ends must be finite");
end Ricemath_Roots;
