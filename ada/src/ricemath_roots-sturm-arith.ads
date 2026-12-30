with Ricemath_Roots.Sturm.Types;

private package Ricemath_Roots.Sturm.Arith
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   function Add (A, B : Int128; Ctx : in out Context) return Int128;

   procedure Bad (Ctx : in out Context; R : Reason_Kind);

   function Degree_Of (P : Poly) return Integer;

   function Dyadic (P : Int128; S : Natural) return Long_Float;

   procedure Finish (Ctx : Context; Count : Natural; Result : out Outcome);

   function Gcd (A, B : Int128) return Int128;

   function Mul (A, B : Int128; Ctx : in out Context) return Int128;

   procedure Overflowed (Ctx : in out Context);

   function Sign (X : Int128) return Integer;

   function Sub (A, B : Int128; Ctx : in out Context) return Int128;

   function To_Float (X : Int128) return Long_Float;
end Ricemath_Roots.Sturm.Arith;
