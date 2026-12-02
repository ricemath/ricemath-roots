with Ada.Containers.Vectors;
with Ada.Strings.Bounded;
package Fixtures with SPARK_Mode => Off is
   --  Test code reads files and parses non-finite values.
   Fixture_Error : exception;
   package Text is new Ada.Strings.Bounded.Generic_Bounded_Length (256);
   package Text_Vectors is new Ada.Containers.Vectors
     (Positive, Text.Bounded_String, Text."=");
   package Field_Rows is new Ada.Containers.Vectors
     (Positive, Text_Vectors.Vector, Text_Vectors."=");
   package Number_Vectors is new Ada.Containers.Vectors
     (Positive, Long_Float);
   type Table is record
      Names : Text_Vectors.Vector;
      Rows  : Field_Rows.Vector;
   end record;
   --  A row of the fixture files, as Row of tests/common/replay.rs.
   type Row is record
      Id, Family : Text.Bounded_String;
      Params     : Number_Vectors.Vector;
      A, B, Root, Halfwidth : Long_Float := 0.0;
      X0, X_Brentq, X_Toms748 : Long_Float := 0.0;
      Has_X0, Has_Brentq, Has_Toms748 : Boolean := False;
   end record;
   package Row_Vectors is new Ada.Containers.Vectors (Positive, Row);
   subtype Row_Vector is Row_Vectors.Vector;
   function Read (Path : String) return Table;
   function Column (T : Table; Name : String) return Integer;
   function Value
     (Field : String; Present : out Boolean) return Long_Float;
   function Rows (Path : String) return Row_Vector;
end Fixtures;
