with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Interfaces;
with Ricemath_Roots.Long_Float_Systems;
package body Test_Systems with SPARK_Mode => Off is
   --  Tests read the reference file in place and use AUnit I/O.
   use Ricemath_Roots;
   use Ricemath_Roots.Long_Float_Systems;
   use type Interfaces.Unsigned_32;
   Data_Path : constant String := "../tests/systems_data/systems.tsv";

   --  The fields of one row of the data file: x0, data and root.
   type Case_Data is record
      X0, Data, Root : Vector (1 .. 100) := [others => 0.0];
      N_X0, N_Data, N_Root : Natural := 0;
   end record;

   procedure Parse (Text : String; V : in out Vector; Count : out Natural) is
      First : Positive := Text'First;
   begin
      Count := 0;
      if Text'Length > 0 and then Text /= "none" then
         for I in Text'First .. Text'Last + 1 loop
            if I > Text'Last or else Text (I) = ';' then
               Count := Count + 1;
               V (Count) := Long_Float'Value (Text (First .. I - 1));
               First := I + 1;
            end if;
         end loop;
      end if;
   end Parse;

   function Load (Name : String) return Case_Data is
      File   : Ada.Text_IO.File_Type;
      Result : Case_Data;
      Found  : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Data_Path);
      while not Found and then not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tabs : array (1 .. 5) of Natural := [others => 0];
            K    : Natural := 0;
         begin
            for I in Line'Range loop
               if Line (I) = ASCII.HT and then K < 4 then
                  K := K + 1;
                  Tabs (K) := I;
               end if;
            end loop;
            if K = 4 and then Line (Line'First .. Tabs (1) - 1) = Name then
               Found := True;
               Parse (Line (Tabs (2) + 1 .. Tabs (3) - 1),
                      Result.X0, Result.N_X0);
               Parse (Line (Tabs (3) + 1 .. Tabs (4) - 1),
                      Result.Data, Result.N_Data);
               Parse (Line (Tabs (4) + 1 .. Line'Last),
                      Result.Root, Result.N_Root);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "case " & Name & " is in the data file");
      return Result;
   end Load;

   function Max_Err (A, B : Vector; N : Natural) return Long_Float is
      M : Long_Float := 0.0;
   begin
      for I in 1 .. N loop
         M := Long_Float'Max (M, abs (A (I) - B (I)));
      end loop;
      return M;
   end Max_Err;

   function Infinity return Long_Float;
   function Infinity return Long_Float is
      Big : Long_Float := Long_Float'Last;
   begin
      Big := Big * 2.0;
      return Big;
   end Infinity;

   procedure Circle (X : Vector; Fx : out Vector; Allowed : out Boolean);
   procedure Circle (X : Vector; Fx : out Vector; Allowed : out Boolean) is
   begin
      Fx (Fx'First) := X (X'First) * X (X'First) + X (X'First + 1)
        * X (X'First + 1) - 4.0;
      Fx (Fx'First + 1) := X (X'First) * X (X'First + 1) - 1.0;
      Allowed := True;
   end Circle;

   procedure Circle_Jac (X : Vector; Jx : out Vector; Allowed : out Boolean);
   procedure Circle_Jac (X : Vector; Jx : out Vector; Allowed : out Boolean) is
   begin
      Jx (Jx'First) := 2.0 * X (X'First);
      Jx (Jx'First + 1) := 2.0 * X (X'First + 1);
      Jx (Jx'First + 2) := X (X'First + 1);
      Jx (Jx'First + 3) := X (X'First);
      Allowed := True;
   end Circle_Jac;

   procedure Rosenbrock (X : Vector; Fx : out Vector; Allowed : out Boolean);
   procedure Rosenbrock (X : Vector; Fx : out Vector; Allowed : out Boolean) is
   begin
      Fx (Fx'First) := 10.0 * (X (X'First + 1) - X (X'First) * X (X'First));
      Fx (Fx'First + 1) := 1.0 - X (X'First);
      Allowed := True;
   end Rosenbrock;

   procedure Rosenbrock_Jac
     (X : Vector; Jx : out Vector; Allowed : out Boolean);
   procedure Rosenbrock_Jac
     (X : Vector; Jx : out Vector; Allowed : out Boolean) is
   begin
      Jx (Jx'First) := -20.0 * X (X'First);
      Jx (Jx'First + 1) := 10.0;
      Jx (Jx'First + 2) := -1.0;
      Jx (Jx'First + 3) := 0.0;
      Allowed := True;
   end Rosenbrock_Jac;

   Linear_Data : Case_Data;
   procedure Linear (X : Vector; Fx : out Vector; Allowed : out Boolean);
   procedure Linear (X : Vector; Fx : out Vector; Allowed : out Boolean) is
      S : Long_Float;
   begin
      for I in 0 .. 3 loop
         S := 0.0;
         for J in 0 .. 3 loop
            S := S + Linear_Data.Data (I * 4 + J + 1) * X (X'First + J);
         end loop;
         Fx (Fx'First + I) := S - Linear_Data.Data (16 + I + 1);
      end loop;
      Allowed := True;
   end Linear;

   procedure Linear_Jac (X : Vector; Jx : out Vector; Allowed : out Boolean);
   procedure Linear_Jac (X : Vector; Jx : out Vector; Allowed : out Boolean) is
      pragma Unreferenced (X);
   begin
      for K in 0 .. 15 loop
         Jx (Jx'First + K) := Linear_Data.Data (K + 1);
      end loop;
      Allowed := True;
   end Linear_Jac;

   procedure No_Root (X : Vector; Fx : out Vector; Allowed : out Boolean);
   procedure No_Root (X : Vector; Fx : out Vector; Allowed : out Boolean) is
   begin
      Fx (Fx'First) := X (X'First) * X (X'First) + 1.0;
      Allowed := True;
   end No_Root;

   procedure Refuse (X : Vector; Fx : out Vector; Allowed : out Boolean);
   procedure Refuse (X : Vector; Fx : out Vector; Allowed : out Boolean) is
   begin
      Fx (Fx'First) := X (X'First);
      Allowed := False;
   end Refuse;

   procedure Not_A_Number (X : Vector; Fx : out Vector; Allowed : out Boolean);
   procedure Not_A_Number (X : Vector; Fx : out Vector; Allowed : out Boolean)
   is
      Zero : constant Long_Float := X (X'First) - X (X'First);
   begin
      Fx (Fx'First) := Zero / Zero;
      Allowed := True;
   end Not_A_Number;

   function Solve_Circle is new Solve_System (Circle);
   function Solve_Circle_Jac is new Solve_System_With_Jacobian
     (Circle, Circle_Jac);
   function Solve_Rosenbrock is new Solve_System (Rosenbrock);
   function Solve_Rosenbrock_Jac is new Solve_System_With_Jacobian
     (Rosenbrock, Rosenbrock_Jac);
   function Solve_Linear is new Solve_System (Linear);
   function Solve_Linear_Jac is new Solve_System_With_Jacobian
     (Linear, Linear_Jac);
   function Solve_No_Root is new Solve_System (No_Root);
   function Solve_Refused is new Solve_System (Refuse);
   function Solve_Nan is new Solve_System (Not_A_Number);

   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      O : System_Options := Default_Options;
   begin
      --  Reference roots of the data file, to the tolerance of the Rust test.
      declare
         C : constant Case_Data := Load ("circle_hyperbola");
         A : constant System_Outcome := Solve_Circle (C.X0 (1 .. C.N_X0));
         B : constant System_Outcome := Solve_Circle_Jac (C.X0 (1 .. C.N_X0));
      begin
         Assert (A.Status = Ok and then B.Status = Ok, "circle runs");
         Assert (A.Root.Stop = Residual and then B.Root.Stop = Residual,
                 "circle stop");
         Assert (Max_Err (A.Root.X, C.Root, 2) < 1.0e-9
                 and then Max_Err (B.Root.X, C.Root, 2) < 1.0e-9,
                 "circle root");
         Assert (A.Root.Jacobian_Evaluations = 0
                 and then B.Root.Jacobian_Evaluations > 0, "jacobian count");
      end;
      declare
         C : constant Case_Data := Load ("rosenbrock");
         A : constant System_Outcome :=
           Solve_Rosenbrock (C.X0 (1 .. C.N_X0));
         B : constant System_Outcome :=
           Solve_Rosenbrock_Jac (C.X0 (1 .. C.N_X0));
      begin
         Assert (A.Status = Ok and then B.Status = Ok, "rosenbrock runs");
         Assert (A.Root.Stop = Residual and then B.Root.Stop = Residual,
                 "rosenbrock stop");
         Assert (Max_Err (A.Root.X, C.Root, 2) < 1.0e-9
                 and then Max_Err (B.Root.X, C.Root, 2) < 1.0e-9,
                 "rosenbrock root");
      end;
      --  A linear system: one Newton step with the exact Jacobian.
      Linear_Data := Load ("linear4");
      declare
         C : constant Case_Data := Linear_Data;
         B : constant System_Outcome := Solve_Linear_Jac (C.X0 (1 .. 4));
         A : constant System_Outcome := Solve_Linear (C.X0 (1 .. 4));
      begin
         Assert (B.Status = Ok and then A.Status = Ok, "linear runs");
         Assert (B.Root.Iterations = 1 and then B.Root.Evaluations = 2
                 and then B.Root.Jacobian_Evaluations = 1, "one step");
         Assert (Max_Err (B.Root.X, C.Root, 4) < 1.0e-13
                 and then Max_Err (A.Root.X, C.Root, 4) < 1.0e-9,
                 "linear root");
         Assert (B.Root.Condition > 1.0 and then B.Root.Condition < 10.0,
                 "condition");
      end;
      --  A system without a root ends with no progress.
      declare
         R : constant System_Outcome := Solve_No_Root ([1.0]);
      begin
         Assert (R.Status = Ok and then R.Root.Stop = No_Progress
                 and then R.Root.Residual >= 1.0, "no root");
      end;
      --  The call limit.
      O.Max_Evals := 2;
      declare
         R : constant System_Outcome := Solve_Circle ([2.0, 0.5], O);
      begin
         Assert (R.Status = Ok and then R.Root.Stop = Evaluation_Limit
                 and then R.Root.Evaluations <= 2, "call limit");
      end;
      --  Invalid input.
      declare
         procedure Reject (R : System_Outcome; Why : System_Reason);
         procedure Reject (R : System_Outcome; Why : System_Reason) is
         begin
            Assert (R.Status = Invalid_Input and then R.Reason = Why,
                    "invalid: " & Text (Why));
         end Reject;
         Empty : constant Vector (1 .. 0) := [];
         Big   : constant Vector (1 .. 51) := [others => 1.0];
         Bad   : System_Options := Default_Options;
      begin
         Reject (Solve_Circle (Empty), Bad_Count);
         Reject (Solve_Circle (Big), Bad_Count);
         Reject (Solve_Circle ([1.0, Infinity]), Bad_Start);
         Bad.F_Tol := -1.0;
         Reject (Solve_Circle ([2.0, 0.5], Bad), Bad_Tolerance);
         Bad := Default_Options;
         Bad.Max_Evals := 0;
         Reject (Solve_Circle ([2.0, 0.5], Bad), Bad_Max_Evals);
         Bad := Default_Options;
         Bad.Has_Scale := True;
         Bad.Scale (1) := 0.0;
         Reject (Solve_Circle ([2.0, 0.5], Bad), Bad_Scale);
         Bad := Default_Options;
         Bad.Has_Step := True;
         Bad.Step (1) := 1.0;
         Bad.Step (2) := -1.0;
         Reject (Solve_Circle ([2.0, 0.5], Bad), Bad_Step);
         Reject (Solve_Refused ([1.0]), Start_Refused);
         Assert (Solve_Nan ([1.0]).Status = Non_Finite_Value, "NaN residual");
      end;
      Assert (Work_Len (2) = 30, "work length");
   end Check_All;

   --  Given docs/ada.md, Then it shows the printed output of the example.
   procedure Doc_Example (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Doc_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Real_IO is new Ada.Text_IO.Float_IO (Long_Float);
      Mark : constant String := "x 1.93185165 y 0.51763809 stop RESIDUAL";
      File : Ada.Text_IO.File_Type;
      Found, Code : Boolean := False;
      R : constant System_Outcome := Solve_Circle ([2.0, 0.5]);
      Line_X, Line_Y : String (1 .. 12);
   begin
      Assert (R.Status = Ok and then R.Root.Stop = Residual, "example runs");
      Real_IO.Put (Line_X, R.Root.X (1), Aft => 8, Exp => 0);
      Real_IO.Put (Line_Y, R.Root.X (2), Aft => 8, Exp => 0);
      Assert ("x " & Line_X (3 .. 12) & " y " & Line_Y (3 .. 12)
              & " stop RESIDUAL" = Mark, "the example prints the document");
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../docs/ada.md");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Found := Found or else Line = Mark;
            Code := Code or else Line = "Solve_Circle ([2.0, 0.5]);";
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found and then Code, "docs/ada.md holds the example");
   end Doc_Example;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Systems of equations");
   end Name;
   overriding procedure Register_Tests (T : in out Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Check_All'Access, "systems of equations");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Doc_Example'Access, "systems example in docs/ada.md");
   end Register_Tests;
end Test_Systems;
