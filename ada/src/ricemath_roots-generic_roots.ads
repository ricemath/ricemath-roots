with Interfaces;
generic
   type Real is digits <>;
package Ricemath_Roots.Generic_Roots with SPARK_Mode => Off is
   --  Free floating inputs include NaN and infinities, as in Rust.
   type Options is record
      Xtol, Rtol : Real;
      Max_Iter   : Interfaces.Unsigned_32;
   end record;
   type Validation_Result (Valid : Boolean := True) is record
      case Valid is
         when False =>
            Reason : Invalid_Reason;
         when True =>
            null;
      end case;
   end record;
   function Default_Options return Options;
   function Tolerance (O : Options; X : Real) return Real;
   function Converged (O : Options; A, B, X : Real) return Boolean;
   function Validate (O : Options) return Validation_Result;
   type Root_Info is record
      Root, Value, Lo, Hi      : Real;
      Iterations, Evaluations : Interfaces.Unsigned_32;
      Stop                    : Stop_Reason;
   end record;
   type Bracket_Info is record
      Lo, Hi, F_Lo, F_Hi : Real;
      Evaluations       : Interfaces.Unsigned_32;
   end record;
end Ricemath_Roots.Generic_Roots;
