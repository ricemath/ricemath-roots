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
   function Is_Sound (R : Root_Outcome; O : Options) return Boolean
   is (if R.Status = Ok
       then
         R.Root.Lo <= R.Root.Root
         and then R.Root.Root <= R.Root.Hi
         and then R.Root.Iterations <= O.Max_Iter);
   --  Halve a sign-changing bracket; accept either order of finite ends.
   --  Errors: Invalid_Input, No_Sign_Change, Non_Finite_Value,
   --  or Iteration_Limit. F may retain local state in its enclosing scope.
   generic
      with function F (X : Real) return Real;
   function Bisect
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   with Post => Is_Sound (Bisect'Result, O);
   --  Brent's safeguarded interpolation; same errors and ends as Bisect.
   generic
      with function F (X : Real) return Real;
   function Brent
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   with Post => Is_Sound (Brent'Result, O);
   --  Midpoint exponential fit: two initial calls, at most two per iteration.
   --  Error: Invalid_Input, No_Sign_Change, Non_Finite_Value, Iteration_Limit.
   generic
      with function F (X : Real) return Real;
   function Ridders
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   with Post => Is_Sound (Ridders'Result, O);
   --  Quadratic interpolation or bisection: two end calls, one per iteration.
   --  Error: Invalid_Input, No_Sign_Change, Non_Finite_Value, Iteration_Limit.
   generic
      with function F (X : Real) return Real;
   function Chandrupatla
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   with Post => Is_Sound (Chandrupatla'Result, O);
   --  Interpolate, truncate, project: two end calls, one per iteration.
   --  Fixed kappa1 = 0.2 / initial width, kappa2 = 2, n0 = 1.
   --  Error: Invalid_Input, No_Sign_Change, Non_Finite_Value, Iteration_Limit.
   generic
      with function F (X : Real) return Real;
   function ITP
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   with Post => Is_Sound (ITP'Result, O);
   --  Cubic interpolation, double secant, bisection: two end calls;
   --  one first-step call, at most four calls per later cycle.
   --  Error: Invalid_Input, No_Sign_Change, Non_Finite_Value, Iteration_Limit.
   generic
      with function F (X : Real) return Real;
   function TOMS748
     (A, B : Real; O : Options := Default_Options) return Root_Outcome
   with Post => Is_Sound (TOMS748'Result, O);
   --  Safeguarded Newton step; F returns the value and the first derivative.
   generic
      with procedure F (X : Real; Value, D1 : out Real);
   function Newton
     (A, B, X0 : Real; O : Options := Default_Options) return Root_Outcome
   with Post => Is_Sound (Newton'Result, O);
   --  Safeguarded Halley step; F also returns the second derivative.
   generic
      with procedure F (X : Real; Value, D1, D2 : out Real);
   function Halley
     (A, B, X0 : Real; O : Options := Default_Options) return Root_Outcome
   with Post => Is_Sound (Halley'Result, O);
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
           or else (Expand_Bracket'Result.Bracket.F_Lo < 0.0)
                   /= (Expand_Bracket'Result.Bracket.F_Hi < 0.0))
          and then Interfaces.Unsigned_64
                     (Expand_Bracket'Result.Bracket.Evaluations)
                   <= 2 + 2 * Interfaces.Unsigned_64 (Max_Steps));

private
   generic
      with procedure F (X : Real; Value, D1, D2 : out Real);
   function Newton_Loop (A, B, X0 : Real; O : Options) return Root_Outcome;
   type Quad is array (Natural range 0 .. 3) of Real;
   function Inverse_Cubic (Px, Py : Quad) return Real;
   function Quadratic_Root
     (Lx, Ly, Hx, Hy, Dx, Dy : Real; Steps : Positive) return Real;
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
