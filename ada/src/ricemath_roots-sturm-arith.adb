with Ricemath_Roots.Sturm.Types;

package body Ricemath_Roots.Sturm.Arith
  with SPARK_Mode => Off
is
   use Ricemath_Roots.Sturm.Types;
   function Add (A, B : Int128; Ctx : in out Context) return Int128 is
      R : Int128 := 0;
   begin
      if (B > 0 and then A > Int128'Last - B)
        or else (B < 0 and then A < Int128'First - B)
      then
         Overflowed (Ctx);
      else
         R := A + B;
      end if;
      return R;
   end Add;

   procedure Bad (Ctx : in out Context; R : Reason_Kind) is
   begin
      if Ctx.Status = Ok then
         Ctx := (Invalid_Input, R);
      end if;
   end Bad;

   function Degree_Of (P : Poly) return Integer is
      D : Integer := -1;
   begin
      for I in reverse Index loop
         if D < 0 and then P (I) /= 0 then
            D := I;
         end if;
      end loop;
      return D;
   end Degree_Of;

   function Dyadic (P : Int128; S : Natural) return Long_Float
   is (To_Float (P) / 2.0**S);

   procedure Finish (Ctx : Context; Count : Natural; Result : out Outcome) is
   begin
      Result :=
        (Status => Ctx.Status,
         Reason => Ctx.Reason,
         Count  => (if Ctx.Status = Ok then Count else 0),
         others => <>);
   end Finish;

   function Gcd (A, B : Int128) return Int128 is
      X : Int128 := A;
      Y : Int128 := B;
      T : Int128;
   begin
      while Y /= 0 loop
         T := X rem Y;
         X := Y;
         Y := T;
      end loop;
      return X;
   end Gcd;

   function Mul (A, B : Int128; Ctx : in out Context) return Int128 is
      R : Int128 := 0;
   begin
      if A /= 0 and then B /= 0 then
         if A = Int128'First
           or else B = Int128'First
           or else abs A > Int128'Last / abs B
         then
            Overflowed (Ctx);
         else
            R := A * B;
         end if;
      end if;
      return R;
   end Mul;

   procedure Overflowed (Ctx : in out Context) is
   begin
      if Ctx.Status = Ok then
         Ctx := (Overflow, None);
      end if;
   end Overflowed;

   function Sign (X : Int128) return Integer
   is (if X < 0 then -1 elsif X > 0 then 1 else 0);

   function Sub (A, B : Int128; Ctx : in out Context) return Int128 is
      R : Int128 := 0;
   begin
      if (B < 0 and then A > Int128'Last + B)
        or else (B > 0 and then A < Int128'First + B)
      then
         Overflowed (Ctx);
      else
         R := A - B;
      end if;
      return R;
   end Sub;

   function To_Float (X : Int128) return Long_Float is
      M      : constant Int128 :=
        (if X = Int128'First then Int128'Last else abs X);
      Acc    : Long_Float := 0.0;
      Shifts : constant array (1 .. 4) of Int128 := [2**96, 2**64, 2**32, 1];
   begin
      for Shift of Shifts loop
         Acc :=
           Acc * 4_294_967_296.0 + Long_Float ((M / Shift) mod 4_294_967_296);
      end loop;
      return (if X < 0 then -Acc else Acc);
   end To_Float;
end Ricemath_Roots.Sturm.Arith;
