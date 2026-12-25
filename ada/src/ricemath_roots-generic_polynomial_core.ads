with Ada.Numerics.Generic_Elementary_Functions;
with Interfaces;
with Ricemath_Roots.Generic_Roots;

generic
   type Real is digits <>;
   with package Solver is new Ricemath_Roots.Generic_Roots (Real);
package Ricemath_Roots.Generic_Polynomial_Core with SPARK_Mode => Off is
   --  Types and helpers of Ricemath_Roots.Generic_Polynomial.
   --  Free floating inputs include NaN and infinities, as in Rust.
   type Real_Array is array (Natural range <>) of Real;
   type Complex is record
      Re, Im : Real;
   end record;
   type Complex_Array is array (Natural range <>) of Complex;
   subtype Options is Solver.Options;
   subtype Error_Info is Solver.Error_Info;
   --  Count roots, with the positive imaginary part of a pair first.
   type Small_Roots is record
      Count  : Natural := 0;
      Re, Im : Real_Array (0 .. 2) := [others => 0.0];
   end record;
   --  Ok: Small holds the roots (Quadratic_Roots, Cubic_Roots) or Sweeps
   --  holds the number of sweeps (Polynomial_Roots). The other field is 0.
   type Outcome (Status : Status_Kind := Ok) is record
      case Status is
         when Ok =>
            Small  : Small_Roots;
            Sweeps : Interfaces.Unsigned_32;

         when No_Sign_Change .. Iteration_Limit =>
            Error : Error_Info (Status);
      end case;
   end record;
   --  Free floating inputs include NaN and infinities, as in Rust.
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Split_Factor : constant Real :=
     Real'Scaling (1.0, (Real'Machine_Mantissa + 1) / 2) + 1.0;
   function Is_Finite (X : Real) return Boolean;
   function Cabs (A : Complex) return Real;
   function Fail (Reason : Invalid_Reason) return Outcome;
   function Fail (E : Error_Info) return Outcome;
   --  The Newton ratio p / p' and whether |p| is at or below the bound.
   procedure Newton_Ratio
     (C : Real_Array; Z : Complex; Ratio : out Complex; Ok : out Boolean);
   function Polish (X0, B, C, D : Real) return Real;
   function Refine (C : Real_Array; Z0 : Complex) return Complex;
   --  Error of a product: P is the rounded product A * B.
   function Product_Error (A, B, P : Real) return Real;
   function Valid_Polynomial (C : Real_Array) return Boolean;
   procedure Solve_Nonzero
     (C        : Real_Array;
      Roots    : in out Complex_Array;
      Work     : in out Real_Array;
      Max_Iter : Interfaces.Unsigned_32;
      Result   : in out Outcome);
end Ricemath_Roots.Generic_Polynomial_Core;
