with Ada.Strings.Fixed;
with Ada.Text_IO;

package body Ricemath_Roots.Generic_Roots.Images
  with SPARK_Mode => Off
is
   --  The text formatting of NaN and infinities is outside SPARK.
   package Real_IO is new Ada.Text_IO.Float_IO (Real);

   function Trim (U : Interfaces.Unsigned_32) return String;
   function Trim (U : Interfaces.Unsigned_32) return String
   is (Ada.Strings.Fixed.Trim
         (Interfaces.Unsigned_32'Image (U), Ada.Strings.Both));

   --  Plain decimal text from the digits and the decimal exponent of a
   --  scientific form d.ddd E+xx.
   function Plain (Digits_Text : String; Exp : Integer) return String;
   function Plain (Digits_Text : String; Exp : Integer) return String is
      N     : constant Integer := Digits_Text'Length;
      Point : constant Integer := Exp + 1;  --  digits before the point
   begin
      if Point <= 0 then
         return "0." & [1 .. -Point => '0'] & Digits_Text;
      elsif Point >= N then
         return Digits_Text & [1 .. Point - N => '0'];
      else
         return
           Digits_Text (Digits_Text'First .. Digits_Text'First + Point - 1)
           & "."
           & Digits_Text (Digits_Text'First + Point .. Digits_Text'Last);
      end if;
   end Plain;

   function Rust_Image (X : Real) return String is
      Neg  : constant Boolean := Real'Copy_Sign (1.0, X) < 0.0;
      Sign : constant String := (if Neg then "-" else "");
      A    : constant Real := abs X;
   begin
      if not (X = X) then
         return "NaN";
      elsif A > Real'Last then
         return Sign & "inf";
      elsif A = 0.0 then
         return Sign & "0";
      end if;
      for N in 1 .. Real'Digits + 4 loop
         declare
            Buf : String (1 .. 80);
         begin
            Real_IO.Put (Buf, A, Aft => N - 1, Exp => 3);
            declare
               S     : constant String :=
                 Ada.Strings.Fixed.Trim (Buf, Ada.Strings.Both);
               E_Pos : constant Natural := Ada.Strings.Fixed.Index (S, "E");
               Mant  : constant String := S (S'First .. E_Pos - 1);
               Digs  : String := Mant;
               Last  : Natural := 0;
            begin
               if Real'Value (S) = A or else N = Real'Digits + 4 then
                  for C of Mant loop
                     if C /= '.' then
                        Last := Last + 1;
                        Digs (Last) := C;
                     end if;
                  end loop;
                  while Last > 1 and then Digs (Last) = '0' loop
                     Last := Last - 1;
                  end loop;
                  return
                    Sign
                    & Plain
                        (Digs (1 .. Last),
                         Integer'Value (S (E_Pos + 1 .. S'Last)));
               end if;
            end;
         end;
      end loop;
      return "";
   end Rust_Image;

   function Image (E : Error_Info) return String
   is (case E.Status is
         when No_Sign_Change   =>
           "no sign change in the bracket ["
           & Rust_Image (E.Lo)
           & ", "
           & Rust_Image (E.Hi)
           & "]: f(lo) = "
           & Rust_Image (E.F_Lo)
           & ", f(hi) = "
           & Rust_Image (E.F_Hi),
         when Non_Finite_Value =>
           "the function returned "
           & Rust_Image (E.Value)
           & " at x = "
           & Rust_Image (E.X),
         when Invalid_Input    => "invalid input: " & Text (E.Reason),
         when Iteration_Limit  =>
           "iteration limit reached after "
           & Trim (E.Iterations)
           & " iterations: best estimate "
           & Rust_Image (E.Best)
           & " in ["
           & Rust_Image (E.Last_Lo)
           & ", "
           & Rust_Image (E.Last_Hi)
           & "]");
end Ricemath_Roots.Generic_Roots.Images;
