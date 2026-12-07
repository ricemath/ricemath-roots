with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Roots.Generic_Types with SPARK_Mode => Off is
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
   type Root_Info is record
      Root, Value, Lo, Hi     : Real;
      Iterations, Evaluations : Interfaces.Unsigned_32;
      Stop                    : Stop_Reason;
   end record;
   type Bracket_Info is record
      Lo, Hi, F_Lo, F_Hi : Real;
      Evaluations        : Interfaces.Unsigned_32;
   end record;
   subtype Error_Status is Status_Kind range No_Sign_Change .. Iteration_Limit;
   type Error_Info (Status : Error_Status := Invalid_Input) is record
      case Status is
         when No_Sign_Change =>
            Lo, Hi, F_Lo, F_Hi : Real;

         when Non_Finite_Value =>
            X, Value : Real;

         when Invalid_Input =>
            Reason : Invalid_Reason;

         when Iteration_Limit =>
            Best, Last_Lo, Last_Hi  : Real;
            Iterations, Evaluations : Interfaces.Unsigned_32;
      end case;
   end record;
   type Root_Outcome (Status : Status_Kind := Ok) is record
      case Status is
         when Ok =>
            Root : Root_Info;

         when No_Sign_Change .. Iteration_Limit =>
            Error : Error_Info (Status);
      end case;
   end record;
   type Bracket_Outcome (Status : Status_Kind := Ok) is record
      case Status is
         when Ok =>
            Bracket : Bracket_Info;

         when No_Sign_Change .. Iteration_Limit =>
            Error : Error_Info (Status);
      end case;
   end record;
end Ricemath_Roots.Generic_Types;
