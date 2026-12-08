generic
package Ricemath_Roots.Generic_Roots.Images with SPARK_Mode => Off is
   --  The text formatting of NaN and infinities is outside SPARK.
   function Rust_Image (X : Real) return String;
   function Image (E : Error_Info) return String;
end Ricemath_Roots.Generic_Roots.Images;
