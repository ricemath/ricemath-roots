with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Roots.Generic_Systems
  with SPARK_Mode => Off
is
   --  The method is the dogleg method of src/system.rs: Householder QR with
   --  column pivoting, a trust region and Broyden updates.
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   use type Interfaces.Unsigned_64;
   Eps  : constant Real := Real'Model_Epsilon;
   Many : constant := Max_Unknowns;
   subtype Sq_Vector is Vector (1 .. Many * Many);
   type Perm_Array is array (1 .. Many) of Positive;
   type Eval_Kind is (Good, Refused, Not_Finite);

   type Workspace is record
      N                    : Natural := 0;
      X, Fv, Fnw, Xn       : Vector (1 .. Many) := [others => 0.0];
      P, Pn, G, T, Jp      : Vector (1 .. Many) := [others => 0.0];
      Beta, Rd, Sc         : Vector (1 .. Many) := [others => 0.0];
      Jac, Qr              : Sq_Vector := [others => 0.0];
      Perm                 : Perm_Array := [others => 1];
      Evals, Jevals, Iters : Interfaces.Unsigned_32 := 0;
      Fail                 : Status_Kind := Ok;
      Reason               : System_Reason := Bad_Count;
      Bad_X, Bad_Value     : Real := 0.0;
   end record;

   function Is_Finite (X : Real) return Boolean
   is (X >= -Real'Last and then X <= Real'Last);

   function Rmax (A, B : Real) return Real
   is (if A /= A or else B > A then B else A);

   function Rmin (A, B : Real) return Real
   is (if A /= A or else B < A then B else A);

   function Sqrt (X : Real) return Real
   is (if X /= X then X else Math.Sqrt (X));

   function Update_Radius (D, Ratio, Pnorm : Real) return Real
   is (if Ratio < 0.25
       then Pnorm * 0.25
       elsif Ratio > 0.75 and then Pnorm >= 0.8 * D
       then 2.0 * D
       else D);

   function Default_Options return System_Options is separate;

   function Dot (A, B : Vector; N : Natural) return Real;
   function Dot (A, B : Vector; N : Natural) return Real is separate;

   function Infinity return Real;
   function Infinity return Real is separate;

   function Max_Abs (A : Vector; N : Natural) return Real;
   function Max_Abs (A : Vector; N : Natural) return Real is separate;

   function Scaled_Norm (W : Workspace) return Real;
   function Scaled_Norm (W : Workspace) return Real is separate;

   generic
      with procedure F (X : Vector; Fx : out Vector; Allowed : out Boolean);
      with procedure Jac (X : Vector; Jx : out Vector; Allowed : out Boolean);
      Use_Jac : Boolean;
   function Solve (X0 : Vector; O : System_Options) return System_Outcome;

   function Solve (X0 : Vector; O : System_Options) return System_Outcome
   is separate;

   function Solve_System
     (X0 : Vector; O : System_Options := Default_Options) return System_Outcome
   is separate;

   function Solve_System_With_Jacobian
     (X0 : Vector; O : System_Options := Default_Options) return System_Outcome
   is separate;

end Ricemath_Roots.Generic_Systems;
