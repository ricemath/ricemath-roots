with Ricemath_Roots.Generic_Roots;
generic
      type Real is digits <>;
      with package R is new Ricemath_Roots.Generic_Roots (Real);
package Ricemath_Roots_C.Generic_Solvers with SPARK_Mode => Off is
      generic with function F (X : Real) return Real;
      function Bisect
        (A, B : Real; O : R.Options := R.Default_Options)
         return R.Root_Outcome;
      generic with function F (X : Real) return Real;
      function Brent
        (A, B : Real; O : R.Options := R.Default_Options)
         return R.Root_Outcome;
      generic with function F (X : Real) return Real;
      function TOMS748
        (A, B : Real; O : R.Options := R.Default_Options)
         return R.Root_Outcome;
      generic with function F (X : Real) return Real;
      function Chandrupatla
        (A, B : Real; O : R.Options := R.Default_Options)
         return R.Root_Outcome;
      generic with function F (X : Real) return Real;
      function ITP
        (A, B : Real; O : R.Options := R.Default_Options)
         return R.Root_Outcome;
      generic with function F (X : Real) return Real;
      function Ridders
        (A, B : Real; O : R.Options := R.Default_Options)
         return R.Root_Outcome;
      generic with procedure F (X : Real; Value, D1 : out Real);
      function Newton
        (A, B, X0 : Real; O : R.Options := R.Default_Options)
         return R.Root_Outcome;
      generic with procedure F (X : Real; Value, D1, D2 : out Real);
      function Halley
        (A, B, X0 : Real; O : R.Options := R.Default_Options)
         return R.Root_Outcome;
      generic with function F (X : Real) return Real;
      function Expand_Bracket
        (A, B, Factor : Real; Max_Steps : U32)
         return R.Bracket_Outcome;
end Ricemath_Roots_C.Generic_Solvers;

with Ricemath_Roots_C.Generic_Solvers;
with Ricemath_Roots.Long_Float_Roots, Ricemath_Roots.Float_Roots;
package Ricemath_Roots_C.Solvers with SPARK_Mode => Off is
   pragma Elaborate_Body;
   --  These library-level instances provide C callback entry points.
   package Long_Float_Roots is new Generic_Solvers
     (Long_Float, Ricemath_Roots.Long_Float_Roots);
   package Float_Roots is new Generic_Solvers
     (Float, Ricemath_Roots.Float_Roots);
end Ricemath_Roots_C.Solvers;
