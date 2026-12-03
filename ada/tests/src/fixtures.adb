with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;
package body Fixtures with SPARK_Mode => Off is
   --  Test code reads files and parses non-finite values.
   use type Interfaces.Unsigned_64;
   use type Ada.Containers.Count_Type;
   function From_Bits is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);

   function Column (T : Table; Name : String) return Integer is
   begin
      for I in 1 .. Natural (T.Names.Length) loop
         if Text.To_String (T.Names (I)) = Name then
            return I - 1;
         end if;
      end loop;
      return -1;
   end Column;

   function Split (Line : String) return Text_Vectors.Vector;
   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
      Have_Names : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Number := Number + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif not Have_Names then
               Result.Names := Split (Line);
               Have_Names := True;
            else
               declare
                  Fields : constant Text_Vectors.Vector := Split (Line);
               begin
                  if Fields.Length /= Result.Names.Length then
                     Ada.Text_IO.Close (File);
                     raise Fixture_Error with
                       "line" & Natural'Image (Number) & ": bad field count";
                  end if;
                  Result.Rows.Append (Fields);
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   function Rows (Path : String) return Row_Vector is
      T      : constant Table := Read (Path);
      Result : Row_Vector;
      function Num
        (F : Text_Vectors.Vector; Name : String) return Long_Float is
        (Long_Float'Value (Text.To_String (F (Column (T, Name) + 1))));
      procedure Opt
        (F : Text_Vectors.Vector; Name : String;
         V : out Long_Float; P : out Boolean);
      procedure Opt
        (F : Text_Vectors.Vector; Name : String;
         V : out Long_Float; P : out Boolean) is
      begin
         V := Value (Text.To_String (F (Column (T, Name) + 1)), P);
      end Opt;
   begin
      for F of T.Rows loop
         declare
            R : Row;
            Params : constant String :=
              Text.To_String (F (Column (T, "params") + 1));
            Start : Positive := Params'First;
            Dummy : Boolean;
         begin
            R.Id := F (Column (T, "id") + 1);
            R.Family := F (Column (T, "family") + 1);
            if Params /= "-" then
               for I in Params'First .. Params'Last + 1 loop
                  if I > Params'Last or else Params (I) = ',' then
                     R.Params.Append (Value (Params (Start .. I - 1), Dummy));
                     Start := I + 1;
                  end if;
               end loop;
            end if;
            R.A := Num (F, "a");
            R.B := Num (F, "b");
            R.Root := Num (F, "root");
            R.Halfwidth := Num (F, "halfwidth");
            Opt (F, "x0", R.X0, R.Has_X0);
            Opt (F, "x_brentq", R.X_Brentq, R.Has_Brentq);
            Opt (F, "x_toms748", R.X_Toms748, R.Has_Toms748);
            Result.Append (R);
         end;
      end loop;
      return Result;
   end Rows;
   function Split (Line : String) return Text_Vectors.Vector is
      Result : Text_Vectors.Vector;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Result.Append (Text.To_Bounded_String (Line (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text.To_Bounded_String (Line (Start .. Line'Last)));
      return Result;
   end Split;

   function Value (Field : String; Present : out Boolean) return Long_Float is
   begin
      Present := Field /= "-";
      if not Present then
         return 0.0;
      elsif Field = "nan" then
         return From_Bits (16#7FF8_0000_0000_0000#);
      elsif Field = "inf" then
         return From_Bits (16#7FF0_0000_0000_0000#);
      elsif Field = "-inf" then
         return From_Bits (16#FFF0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Field);
   end Value;

end Fixtures;
