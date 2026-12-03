private generic
package Ricemath_Roots.Generic_Roots.Float_Ops with SPARK_Mode => Off is
   --  NaN and infinity follow IEEE arithmetic rather than SPARK rules.
   Epsilon      : constant Real := Real'Model_Epsilon;
   Max_Value    : constant Real := Real'Last;
   Min_Positive : constant Real := Real'Scaling (1.0, Real'Model_Emin - 1);
   function Is_NaN (X : Real) return Boolean
   is (X /= X);
   function Is_Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);
   function Next_Up (X : Real) return Real;
   function Next_Down (X : Real) return Real
   is (-Next_Up (-X));
   function Midpoint (A, B : Real) return Real;
   function Opposite_Signs (A, B : Real) return Boolean
   is ((A < 0.0 and then B > 0.0) or else (A > 0.0 and then B < 0.0));
   function Fmin (A, B : Real) return Real
   is (if Is_NaN (A) or else B < A then B else A);
   function Fmax (A, B : Real) return Real
   is (if Is_NaN (A) or else B > A then B else A);
   function Copy_Sign (X, Sign : Real) return Real
   is (Real'Copy_Sign (X, Sign));
   function Ceiling (X : Real) return Real
   is (Real'Ceiling (X));
   function Floor (X : Real) return Real
   is (Real'Floor (X));
   function Sqrt (X : Real) return Real;
end Ricemath_Roots.Generic_Roots.Float_Ops;
