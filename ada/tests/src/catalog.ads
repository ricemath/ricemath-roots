package Catalog with SPARK_Mode => Off is -- Test arithmetic.
   type Family_Name is (F1, F2, F3, F4, F5, Aps01, Aps02, Aps03, Aps04,
      Aps05, Aps06, Aps07, Aps08, Aps09, Aps10, Aps11, Aps12, Aps13, Aps14,
      Aps15, Fun1, Fun2, Fun3, Fun4, Fun5, Fun6, Fun7, Fun8, Fun9);
   subtype Wide is Long_Float;
   type Param_Array is array (Positive range 1 .. 2) of Wide;
   type Problem is record
      Family : Family_Name; Params : Param_Array := [others => 0.0];
      Count : Natural := 0;
   end record;
   function Known (Family : String) return Boolean;
   function F (P : Problem; X : Long_Float) return Long_Float;
   function Derivative (P : Problem; X : Wide; S : Boolean;
                        Has : out Boolean) return Wide;
   function D1 (P : Problem; X : Wide; Has : out Boolean) return Wide is
     (Derivative (P, X, False, Has));
   function D2 (P : Problem; X : Wide; Has : out Boolean) return Wide is
     (Derivative (P, X, True, Has));
end Catalog;
