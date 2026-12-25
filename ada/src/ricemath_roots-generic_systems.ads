with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Roots.Generic_Systems with SPARK_Mode => Off is
   --  Roots of n equations in n unknowns, 1 <= n <= Max_Unknowns.
   --  Free floating inputs include NaN and infinities, as in Rust.
   use type Interfaces.Unsigned_32;
   Max_Unknowns : constant := 50;
   type Vector is array (Positive range <>) of Real;
   --  Work length of the Rust code: 2 n^2 + 11 n. The Ada code keeps its
   --  work memory on the stack; the function is here for parity.
   function Work_Len (N : Natural) return Natural
   is (2 * N * N + 11 * N);
   type System_Stop is (Residual, Step, No_Progress, Evaluation_Limit);
   type System_Reason is
     (Bad_Count,
      Bad_Start,
      Bad_Tolerance,
      Bad_Max_Evals,
      Bad_Scale,
      Bad_Step,
      Start_Refused,
      Step_Refused,
      Jacobian_Refused,
      Jacobian_Not_Finite);
   function Text (R : System_Reason) return String
   is (case R is
         when Bad_Count           => "the number of unknowns must be 1 to 50",
         when Bad_Start           => "the start point is not finite",
         when Bad_Tolerance       =>
           "f_tol and x_tol must be finite and at least 0",
         when Bad_Max_Evals       => "max_evals must be at least 1",
         when Bad_Scale           => "scale needs n finite values above 0",
         when Bad_Step            => "step needs n finite values above 0",
         when Start_Refused       => "the start point is not allowed",
         when Step_Refused        =>
           "a difference step leaves the allowed region",
         when Jacobian_Refused    => "the Jacobian refuses the point",
         when Jacobian_Not_Finite =>
           "the Jacobian has a non-finite entry");
   --  Scale and Step are used when Has_Scale or Has_Step is true; their
   --  first n entries must be finite and above 0.
   type System_Options is record
      F_Tol, X_Tol       : Real;
      Max_Evals          : Interfaces.Unsigned_32;
      Has_Scale, Has_Step : Boolean;
      Scale, Step        : Vector (1 .. Max_Unknowns);
   end record;
   function Default_Options return System_Options;
   --  X and F hold N values; the rest is zero.
   type System_Root is record
      Stop                      : System_Stop;
      Residual, Condition       : Real;
      Iterations, Evaluations   : Interfaces.Unsigned_32;
      Jacobian_Evaluations      : Interfaces.Unsigned_32;
      N                         : Natural;
      X, F                      : Vector (1 .. Max_Unknowns);
   end record;
   --  Errors: Invalid_Input (a reason) and Non_Finite_Value (x, value).
   type System_Outcome (Status : Status_Kind := Ok) is record
      case Status is
         when Ok =>
            Root : System_Root;

         when Non_Finite_Value =>
            X, Value : Real;

         when Invalid_Input =>
            Reason : System_Reason;

         when No_Sign_Change | Iteration_Limit =>
            null;
      end case;
   end record;
   --  F fills the residuals Fx for the point X, or sets Allowed to false
   --  when the point is not allowed.
   generic
      with procedure F (X : Vector; Fx : out Vector; Allowed : out Boolean);
   function Solve_System
     (X0 : Vector; O : System_Options := Default_Options)
      return System_Outcome;
   --  Jac fills the row-major n*n Jacobian: Jx ((I - 1) * N + J) is the
   --  derivative of equation I by unknown J.
   generic
      with procedure F (X : Vector; Fx : out Vector; Allowed : out Boolean);
      with procedure Jac (X : Vector; Jx : out Vector; Allowed : out Boolean);
   function Solve_System_With_Jacobian
     (X0 : Vector; O : System_Options := Default_Options)
      return System_Outcome;
end Ricemath_Roots.Generic_Systems;
