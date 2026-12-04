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
with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Roots.Generic_Roots with SPARK_Mode => Off is
   use type Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_64;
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

         when others =>
            Error : Error_Info (Status);
      end case;
   end record;
   type Bracket_Outcome (Status : Status_Kind := Ok) is record
      case Status is
         when Ok =>
            Bracket : Bracket_Info;

         when others =>
            Error : Error_Info (Status);
      end case;
   end record;
   --  Halve a sign-changing bracket; accept either order of finite ends.
   --  Errors: Invalid_Input, No_Sign_Change, Non_Finite_Value,
   --  or Iteration_Limit. F may retain local state in its enclosing scope.
   generic
      with function F (X : Real) return Real;
   function Bisect
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   with
     Post =>
       (if Bisect'Result.Status = Ok
        then
          Bisect'Result.Root.Lo <= Bisect'Result.Root.Root
          and then Bisect'Result.Root.Root <= Bisect'Result.Root.Hi
          and then Bisect'Result.Root.Iterations <= O.Max_Iter);
   --  Brent's safeguarded interpolation; same errors and ends as Bisect.
   generic
      with function F (X : Real) return Real;
   function Brent
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   with
     Post =>
       (if Brent'Result.Status = Ok
        then
          Brent'Result.Root.Lo <= Brent'Result.Root.Root
          and then Brent'Result.Root.Root <= Brent'Result.Root.Hi
          and then Brent'Result.Root.Iterations <= O.Max_Iter);
   --  Midpoint exponential fit: two initial calls, at most two per iteration.
   --  Error: Invalid_Input, No_Sign_Change, Non_Finite_Value, Iteration_Limit.
   generic
      with function F (X : Real) return Real;
   function Ridders
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   with
     Post =>
       (if Ridders'Result.Status = Ok
        then
          Ridders'Result.Root.Lo <= Ridders'Result.Root.Root
          and then Ridders'Result.Root.Root <= Ridders'Result.Root.Hi
          and then Ridders'Result.Root.Iterations <= O.Max_Iter);
   --  Quadratic interpolation or bisection: two end calls, one per iteration.
   --  Error: Invalid_Input, No_Sign_Change, Non_Finite_Value, Iteration_Limit.
   generic
      with function F (X : Real) return Real;
   function Chandrupatla
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   with
     Post =>
       (if Chandrupatla'Result.Status = Ok
        then
          Chandrupatla'Result.Root.Lo <= Chandrupatla'Result.Root.Root
          and then Chandrupatla'Result.Root.Root <= Chandrupatla'Result.Root.Hi
          and then Chandrupatla'Result.Root.Iterations <= O.Max_Iter);
   --  Interpolate, truncate, project: two end calls, one per iteration.
   --  Fixed kappa1 = 0.2 / initial width, kappa2 = 2, n0 = 1.
   --  Error: Invalid_Input, No_Sign_Change, Non_Finite_Value, Iteration_Limit.
   generic
      with function F (X : Real) return Real;
   function ITP
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   with
     Post =>
       (if ITP'Result.Status = Ok
        then
          ITP'Result.Root.Lo <= ITP'Result.Root.Root
          and then ITP'Result.Root.Root <= ITP'Result.Root.Hi
          and then ITP'Result.Root.Iterations <= O.Max_Iter);
   --  Cubic interpolation, double secant, bisection: two end calls;
   --  one first-step call, at most four calls per later cycle.
   --  Error: Invalid_Input, No_Sign_Change, Non_Finite_Value, Iteration_Limit.
   generic
      with function F (X : Real) return Real;
   function TOMS748
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   with
     Post =>
       (if TOMS748'Result.Status = Ok
        then
          TOMS748'Result.Root.Lo <= TOMS748'Result.Root.Root
          and then TOMS748'Result.Root.Root <= TOMS748'Result.Root.Hi
          and then TOMS748'Result.Root.Iterations <= O.Max_Iter);
   --  Safeguarded Newton step; F returns the value and the first derivative.
   generic
      with procedure F (X : Real; Value, D1 : out Real);
   function Newton
     (A, B, X0 : Real; O : Options := Default_Options) return Root_Outcome
   with
     Post =>
       (if Newton'Result.Status = Ok
        then
          Newton'Result.Root.Lo <= Newton'Result.Root.Root
          and then Newton'Result.Root.Root <= Newton'Result.Root.Hi
          and then Newton'Result.Root.Iterations <= O.Max_Iter);
   --  Safeguarded Halley step; F also returns the second derivative.
   generic
      with procedure F (X : Real; Value, D1, D2 : out Real);
   function Halley
     (A, B, X0 : Real; O : Options := Default_Options) return Root_Outcome
   with
     Post =>
       (if Halley'Result.Status = Ok
        then
          Halley'Result.Root.Lo <= Halley'Result.Root.Root
          and then Halley'Result.Root.Root <= Halley'Result.Root.Hi
          and then Halley'Result.Root.Iterations <= O.Max_Iter);
   --  Grow the interval about its centre until the signs differ.
   generic
      with function F (X : Real) return Real;
   function Expand_Bracket
     (A, B, Factor : Real; Max_Steps : Interfaces.Unsigned_32)
      return Bracket_Outcome
   with
     Post =>
       (if Expand_Bracket'Result.Status = Ok
        then
          (Expand_Bracket'Result.Bracket.F_Lo = 0.0
           or else Expand_Bracket'Result.Bracket.F_Hi = 0.0
           or else
             (Expand_Bracket'Result.Bracket.F_Lo < 0.0)
             /= (Expand_Bracket'Result.Bracket.F_Hi < 0.0))
          and then Interfaces.Unsigned_64
                     (Expand_Bracket'Result.Bracket.Evaluations)
                   <= 2 + 2 * Interfaces.Unsigned_64 (Max_Steps));

private
   generic
      with procedure F (X : Real; Value, D1, D2 : out Real);
   function Newton_Loop (A, B, X0 : Real; O : Options) return Root_Outcome;
   --  Base 2 logarithm with the bits of libm: Log2f up to 6 digits.
   function Log2_T (X : Real) return Real;
   generic
      with function F (X : Real) return Real;
   procedure Start
     (A, B   : Real;
      O      : Options;
      State  : out Bracket_Info;
      Done   : out Boolean;
      Result : out Root_Outcome);
end Ricemath_Roots.Generic_Roots;
with Ricemath_Roots.Generic_Roots.Float_Ops;
with Ricemath_Roots.Libm_Log2;

package body Ricemath_Roots.Generic_Roots
  with SPARK_Mode => Off
is
   --  Free floating inputs include NaN and infinities, as in Rust.
   package Ops is new Ricemath_Roots.Generic_Roots.Float_Ops;
   function Bisect
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   function Brent
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   function Chandrupatla
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   function Log2_T (X : Real) return Real
   is (if Real'Digits <= 6
       then Real (Libm_Log2.Log2f (Interfaces.IEEE_Float_32 (X)))
       else Real (Libm_Log2.Log2 (Interfaces.IEEE_Float_64 (X))));
   function Default_Options return Options is
      Xtol_64 : constant Long_Float := 2.0e-12;
   begin
      return (Real (Xtol_64), 4.0 * Real'Model_Epsilon, 100);
   end Default_Options;
   function Expand_Bracket
     (A, B, Factor : Real; Max_Steps : Interfaces.Unsigned_32)
      return Bracket_Outcome
   is separate;
   function Halley
     (A, B, X0 : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   function ITP
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   function Newton
     (A, B, X0 : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   function Newton_Loop
     (A, B, X0 : Real; O : Options) return Root_Outcome is separate;
   function Ridders
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   procedure Start
     (A, B   : Real;
      O      : Options;
      State  : out Bracket_Info;
      Done   : out Boolean;
      Result : out Root_Outcome)
   is separate;
   function TOMS748
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   is separate;
   function Tolerance (O : Options; X : Real) return Real
   is (O.Xtol + O.Rtol * abs X);
   function Converged (O : Options; A, B, X : Real) return Boolean
   is (abs (B - A) <= Tolerance (O, X));
   function Validate (O : Options) return Validation_Result
   is (if not (O.Xtol >= 0.0 and then O.Xtol <= Real'Last)
       then (Valid => False, Reason => Bad_Xtol)
       elsif not (O.Rtol >= 0.0 and then O.Rtol <= Real'Last)
       then (Valid => False, Reason => Bad_Rtol)
       elsif O.Max_Iter = 0
       then (Valid => False, Reason => Bad_Max_Iter)
       else (Valid => True));
end Ricemath_Roots.Generic_Roots;
with Ricemath_Roots.Generic_Roots;
--  SPARK_Mode => Off is inherited from the generic for free float inputs.

package Ricemath_Roots.Long_Float_Roots is new
  Ricemath_Roots.Generic_Roots (Long_Float);
with Ricemath_Roots.Generic_Roots;
--  SPARK_Mode => Off is inherited from the generic for free float inputs.

package Ricemath_Roots.Float_Roots is new Ricemath_Roots.Generic_Roots (Float);
