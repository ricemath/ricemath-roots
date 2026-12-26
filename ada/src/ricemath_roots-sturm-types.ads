package Ricemath_Roots.Sturm.Types
  with SPARK_Mode => Off
is
   --  Types of the exact arithmetic, shared by the child packages.
   Len  : constant := Max_Degree + 1;
   Zero : constant Poly := [others => 0];
   type Context is record
      Status : Result_Status := Ok;
      Reason : Reason_Kind := None;
   end record;
   type Square_Free is record
      Part       : Poly;
      Degree     : Natural;
      Gcd_Degree : Natural;
   end record;
   type Pt_Kind is (Neg_Inf, Pos_Inf, Rational);
   type Pt is record
      Kind     : Pt_Kind;
      Num, Den : Int128;
   end record;
   type Float_Poly is array (Index) of Long_Float;
   type Frame is record
      Lo, Hi : Int128;
      S, K   : Natural;
   end record;
   type Frame_Stack is array (1 .. 128) of Frame;
end Ricemath_Roots.Sturm.Types;
