with Ada.Strings.Fixed;
with Ada.Text_IO; use Ada.Text_IO;
with Interfaces;
with Ricemath_Roots; use Ricemath_Roots;
with Ricemath_Roots.Long_Float_Roots;
with Ricemath_Roots.Generic_Roots.Images;
procedure Example with SPARK_Mode => Off is
   --  The example prints floating results and keeps callback state.
   package R renames Ricemath_Roots.Long_Float_Roots;
   package Images is new R.Images;
   package Real_IO is new Ada.Text_IO.Float_IO (Long_Float);
   Calls : Natural := 0;
   function Count (N : Interfaces.Unsigned_32) return String;
   function Count (N : Interfaces.Unsigned_32) return String is
     (Ada.Strings.Fixed.Trim
        (Interfaces.Unsigned_32'Image (N), Ada.Strings.Both));
   function F (X : Long_Float) return Long_Float;
   procedure Derivative (X : Long_Float; Value, D1 : out Long_Float);
   procedure Derivative (X : Long_Float; Value, D1 : out Long_Float) is
   begin
      Value := F (X);
      D1 := 2.0 * X;
   end Derivative;
   function F (X : Long_Float) return Long_Float is
   begin
      Calls := Calls + 1;
      return X * X - 2.0;
   end F;
   function No_Root (X : Long_Float) return Long_Float is (X * X + 1.0);
   function Bisect is new R.Bisect (F);
   function Brent is new R.Brent (F);
   function Newton is new R.Newton (Derivative);
   function Expand is new R.Expand_Bracket (F);
   function Reject is new R.Brent (No_Root);
   procedure Show (Label : String; Result : R.Root_Outcome);
   procedure Show (Label : String; Result : R.Root_Outcome) is
   begin
      if Result.Status /= Ok then
         Put_Line (Images.Image (Result.Error));
         raise Program_Error with "unexpected solver error";
      end if;
      Put (Label & " root ");
      Real_IO.Put (Result.Root.Root, Fore => 1, Aft => 11, Exp => 0);
      New_Line;
      Put_Line ("stop " & Stop_Reason'Image (Result.Root.Stop));
      Put_Line ("iterations " & Count (Result.Root.Iterations)
                & " evaluations " & Count (Result.Root.Evaluations));
   end Show;
begin
   Show ("bisect", Bisect (0.0, 2.0));
   --  docs:start
   declare
      Result : constant R.Root_Outcome := Brent (0.0, 2.0);
   begin
      Show ("brent", Result);
   end;
   --  docs:end
   Show ("newton", Newton (0.0, 2.0, 1.0));
   declare
      Result : constant R.Bracket_Outcome := Expand (0.0, 0.5, 2.0, 10);
   begin
      if Result.Status /= Ok then
         raise Program_Error with Images.Image (Result.Error);
      end if;
      Put ("expanded [");
      Real_IO.Put (Result.Bracket.Lo, Fore => 1, Aft => 11, Exp => 0);
      Put (", ");
      Real_IO.Put (Result.Bracket.Hi, Fore => 1, Aft => 11, Exp => 0);
      Put_Line ("] evaluations " & Count (Result.Bracket.Evaluations));
   end;
   --  docs:start
   declare
      Result : constant R.Root_Outcome := Reject (-1.0, 1.0);
   begin
      Put_Line ("error " & Status_Kind'Image (Result.Status));
      if Result.Status = No_Sign_Change then
         Put_Line (Images.Image (Result.Error));
      end if;
   end;
   --  docs:end
   Put_Line ("callback calls" & Natural'Image (Calls));
end Example;
