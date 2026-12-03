with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Interfaces;
with Catalog;
with Ricemath_Roots.Generic_Roots;
pragma Elaborate_All (Ricemath_Roots.Generic_Roots);
generic
   type Real is digits <>;
   with package Roots is new Ricemath_Roots.Generic_Roots (Real);
   Fixture_Path : String;
package Generic_Replay with SPARK_Mode => Off is
   --  Test helpers use fixture I/O, mutable probes and failure messages.
   subtype Counter is Interfaces.Unsigned_32;
   type Case_Data is record
      Id, Family : Unbounded_String;
      P : Catalog.Problem;
      A, B, X0 : Real := 0.0;
      Has_X0 : Boolean;
      Oracle, Halfwidth : Long_Float;
      Brentq, Toms748 : Unbounded_String;
   end record;
   type Probe is record
      P : Catalog.Problem;
      Calls : Counter := 0;
   end record;
   function F (P : in out Probe; X : Real) return Real;
   procedure D1 (P : in out Probe; X : Real; V, D : out Real);
   procedure D2 (P : in out Probe; X : Real; V, D, DD : out Real);
   function Bisection_Bound (C : Case_Data) return Counter;
   function Check (C : Case_Data; O : Roots.Options; R : Roots.Root_Info)
      return String;
   generic
      with procedure Visit (C : Case_Data);
   procedure Read_Rows;
   type Report is record
      Rows, Skipped : Natural := 0;
      Evaluations : Long_Long_Integer := 0;
   end record;
   generic
      with procedure Solver (C : Case_Data; P : in out Probe;
                             O : Roots.Options;
                             Result : out Roots.Root_Outcome;
                             Run : out Boolean);
      with function Bound (C : Case_Data) return Counter;
   procedure Replay (Result : out Report);
end Generic_Replay;
