with Ada.Exceptions;
with Ada.Unchecked_Conversion;
with System.Address_To_Access_Conversions;

package body Ricemath_Roots_C.Generic_Solvers
  with SPARK_Mode => Off
is
   --  Foreign callbacks and address conversion are outside SPARK.
   --  Contexts live until the synchronous C call and reraising complete.
   use Ricemath_Roots;
   use Ada.Exceptions;
   use type I32;
   type Values is record
      V, D, DD : Real;
   end record;
   type Callback is access function (X : Real) return Values;
   type Context is record
      F      : Callback;
      Failed : Boolean := False;
      Error  : Exception_Occurrence;
   end record;
   package Addresses is new System.Address_To_Access_Conversions (Context);
   function As_Float is new Ada.Unchecked_Conversion (U32, F32);
   Nan : constant Real := Real (As_Float (16#7FC0_0000#));
   function Trampoline0 (X : F64; Ctx : System.Address) return F64
   with Convention => C;

   procedure Trampoline1 (X : F64; Ctx : System.Address; V, D : access F64)
   with Convention => C;

   procedure Trampoline2 (X : F64; Ctx : System.Address; V, D, DD : access F64)
   with Convention => C;

   function Trampoline0_F32 (X : F32; Ctx : System.Address) return F32
   with Convention => C;

   procedure Trampoline1_F32 (X : F32; Ctx : System.Address; V, D : access F32)
   with Convention => C;

   procedure Trampoline2_F32
     (X : F32; Ctx : System.Address; V, D, DD : access F32)
   with Convention => C;
   function Eval (X : Real; Ctx : System.Address) return Values;

   type Outcomes is record
      Root    : R.Root_Outcome;
      Bracket : R.Bracket_Outcome;
   end record;
   function Execute
     (Mode    : Natural;
      F       : Callback;
      A, B, X : Real;
      O       : R.Options;
      Steps   : U32 := 0) return Outcomes;

   function Bisect
     (A, B : Real; O : R.Options := R.Default_Options) return R.Root_Outcome
   is
      function Wrapper (X : Real) return Values;
      function Wrapper (X : Real) return Values is
         V : Values;
      begin
         V := (F (X), 0.0, 0.0);
         return V;
      end Wrapper;
   begin
      return Execute (0, Wrapper'Unrestricted_Access, A, B, 0.0, O).Root;
   end Bisect;
   function Brent
     (A, B : Real; O : R.Options := R.Default_Options) return R.Root_Outcome
   is
      function Wrapper (X : Real) return Values;
      function Wrapper (X : Real) return Values is
         V : Values;
      begin
         V := (F (X), 0.0, 0.0);
         return V;
      end Wrapper;
   begin
      return Execute (1, Wrapper'Unrestricted_Access, A, B, 0.0, O).Root;
   end Brent;
   function Chandrupatla
     (A, B : Real; O : R.Options := R.Default_Options) return R.Root_Outcome
   is
      function Wrapper (X : Real) return Values;
      function Wrapper (X : Real) return Values is
         V : Values;
      begin
         V := (F (X), 0.0, 0.0);
         return V;
      end Wrapper;
   begin
      return Execute (3, Wrapper'Unrestricted_Access, A, B, 0.0, O).Root;
   end Chandrupatla;
   function Eval (X : Real; Ctx : System.Address) return Values is
      C : constant Addresses.Object_Pointer := Addresses.To_Pointer (Ctx);
   begin
      if C.Failed then
         return (Nan, Nan, Nan);
      end if;
      return C.F (X);
   exception
      when E : others =>
         Save_Occurrence (C.Error, E);
         C.Failed := True;
         return (Nan, Nan, Nan);
   end Eval;
   function Execute
     (Mode    : Natural;
      F       : Callback;
      A, B, X : Real;
      O       : R.Options;
      Steps   : U32 := 0) return Outcomes
   is
      C                      : aliased Context;
      Status                 : I32;
      Answer                 : Outcomes;
      Root                   : R.Root_Info;
      Bracket                : R.Bracket_Info;
      Dx, Dv, Lo, Hi, Fl, Fh : Real;
      Reason                 : Interfaces.C.char_array (0 .. 63);
      Error                  : R.Error_Info;
   begin
      C.F := F;
      if Real'Size = 64 then
         declare
            Opt    : aliased Rm_Roots_Options :=
              (F64 (O.Xtol), F64 (O.Rtol), O.Max_Iter);
            Res    : aliased Rm_Roots_Result;
            Br     : aliased Rm_Roots_Bracket;
            Detail : aliased Rm_Roots_Error;
         begin
            Status :=
              (case Mode is
                 when 0      =>
                   Rm_Roots_Bisect_Detail
                     (Trampoline0'Unrestricted_Access,
                      C'Address,
                      F64 (A),
                      F64 (B),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when 1      =>
                   Rm_Roots_Brent_Detail
                     (Trampoline0'Unrestricted_Access,
                      C'Address,
                      F64 (A),
                      F64 (B),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when 2      =>
                   Rm_Roots_Toms748_Detail
                     (Trampoline0'Unrestricted_Access,
                      C'Address,
                      F64 (A),
                      F64 (B),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when 3      =>
                   Rm_Roots_Chandrupatla_Detail
                     (Trampoline0'Unrestricted_Access,
                      C'Address,
                      F64 (A),
                      F64 (B),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when 4      =>
                   Rm_Roots_Itp_Detail
                     (Trampoline0'Unrestricted_Access,
                      C'Address,
                      F64 (A),
                      F64 (B),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when 5      =>
                   Rm_Roots_Ridders_Detail
                     (Trampoline0'Unrestricted_Access,
                      C'Address,
                      F64 (A),
                      F64 (B),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when 6      =>
                   Rm_Roots_Newton_Detail
                     (Trampoline1'Unrestricted_Access,
                      C'Address,
                      F64 (A),
                      F64 (B),
                      F64 (X),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when 7      =>
                   Rm_Roots_Halley_Detail
                     (Trampoline2'Unrestricted_Access,
                      C'Address,
                      F64 (A),
                      F64 (B),
                      F64 (X),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when others =>
                   Rm_Roots_Expand_Bracket_Detail
                     (Trampoline0'Unrestricted_Access,
                      C'Address,
                      F64 (A),
                      F64 (B),
                      F64 (X),
                      Steps,
                      Br'Access,
                      Detail'Access));
            if not C.Failed then
               if Status = 0 or else Status = 4 then
                  if Mode = 8 then
                     Bracket :=
                       (Real (Br.Lo),
                        Real (Br.Hi),
                        Real (Br.F_Lo),
                        Real (Br.F_Hi),
                        Br.Evaluations);
                  else
                     Root :=
                       (Real (Res.Root),
                        Real (Res.Value),
                        Real (Res.Lo),
                        Real (Res.Hi),
                        Res.Iterations,
                        Res.Evaluations,
                        (if Status = 0
                         then Stop_Reason'Val (Res.Stop - 1)
                         else Exact_Zero));
                  end if;
               end if;
               Dx := Real (Detail.X);
               Dv := Real (Detail.Value);
               Lo := Real (Detail.Lo);
               Hi := Real (Detail.Hi);
               Fl := Real (Detail.F_Lo);
               Fh := Real (Detail.F_Hi);
               Reason := Detail.Reason;
            end if;
         end;
      else
         declare
            Opt    : aliased Rm_Roots_Options_F32 :=
              (F32 (O.Xtol), F32 (O.Rtol), O.Max_Iter);
            Res    : aliased Rm_Roots_Result_F32;
            Br     : aliased Rm_Roots_Bracket_F32;
            Detail : aliased Rm_Roots_Error_F32;
         begin
            Status :=
              (case Mode is
                 when 0      =>
                   Rm_Roots_Bisect_Detail_F32
                     (Trampoline0_F32'Unrestricted_Access,
                      C'Address,
                      F32 (A),
                      F32 (B),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when 1      =>
                   Rm_Roots_Brent_Detail_F32
                     (Trampoline0_F32'Unrestricted_Access,
                      C'Address,
                      F32 (A),
                      F32 (B),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when 2      =>
                   Rm_Roots_Toms748_Detail_F32
                     (Trampoline0_F32'Unrestricted_Access,
                      C'Address,
                      F32 (A),
                      F32 (B),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when 3      =>
                   Rm_Roots_Chandrupatla_Detail_F32
                     (Trampoline0_F32'Unrestricted_Access,
                      C'Address,
                      F32 (A),
                      F32 (B),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when 4      =>
                   Rm_Roots_Itp_Detail_F32
                     (Trampoline0_F32'Unrestricted_Access,
                      C'Address,
                      F32 (A),
                      F32 (B),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when 5      =>
                   Rm_Roots_Ridders_Detail_F32
                     (Trampoline0_F32'Unrestricted_Access,
                      C'Address,
                      F32 (A),
                      F32 (B),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when 6      =>
                   Rm_Roots_Newton_Detail_F32
                     (Trampoline1_F32'Unrestricted_Access,
                      C'Address,
                      F32 (A),
                      F32 (B),
                      F32 (X),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when 7      =>
                   Rm_Roots_Halley_Detail_F32
                     (Trampoline2_F32'Unrestricted_Access,
                      C'Address,
                      F32 (A),
                      F32 (B),
                      F32 (X),
                      Opt'Access,
                      Res'Access,
                      Detail'Access),
                 when others =>
                   Rm_Roots_Expand_Bracket_Detail_F32
                     (Trampoline0_F32'Unrestricted_Access,
                      C'Address,
                      F32 (A),
                      F32 (B),
                      F32 (X),
                      Steps,
                      Br'Access,
                      Detail'Access));
            if not C.Failed then
               if Status = 0 or else Status = 4 then
                  if Mode = 8 then
                     Bracket :=
                       (Real (Br.Lo),
                        Real (Br.Hi),
                        Real (Br.F_Lo),
                        Real (Br.F_Hi),
                        Br.Evaluations);
                  else
                     Root :=
                       (Real (Res.Root),
                        Real (Res.Value),
                        Real (Res.Lo),
                        Real (Res.Hi),
                        Res.Iterations,
                        Res.Evaluations,
                        (if Status = 0
                         then Stop_Reason'Val (Res.Stop - 1)
                         else Exact_Zero));
                  end if;
               end if;
               Dx := Real (Detail.X);
               Dv := Real (Detail.Value);
               Lo := Real (Detail.Lo);
               Hi := Real (Detail.Hi);
               Fl := Real (Detail.F_Lo);
               Fh := Real (Detail.F_Hi);
               Reason := Detail.Reason;
            end if;
         end;
      end if;
      if C.Failed then
         Reraise_Occurrence (C.Error);
      end if;
      case Status is
         when 0      =>
            if Mode = 8 then
               Answer.Bracket := (Ok, Bracket);
            else
               Answer.Root := (Ok, Root);
            end if;
            return Answer;

         when 1      =>
            Error := (No_Sign_Change, Lo, Hi, Fl, Fh);

         when 2      =>
            Error := (Non_Finite_Value, Dx, Dv);

         when 3      =>
            declare
               Text  : constant String := Interfaces.C.To_Ada (Reason);
               Found : Boolean := False;
            begin
               for Why in Invalid_Reason loop
                  if Ricemath_Roots.Text (Why) = Text then
                     Error := (Invalid_Input, Why);
                     Found := True;
                  end if;
               end loop;
               if not Found then
                  raise Program_Error with Text;
               end if;
            end;

         when 4      =>
            Error :=
              (Iteration_Limit, Dx, Lo, Hi, Root.Iterations, Root.Evaluations);

         when others =>
            raise Program_Error
              with Interfaces.C.Strings.Value (Rm_Roots_Status_Name (Status));
      end case;
      case Error.Status is
         when No_Sign_Change   =>
            return ((No_Sign_Change, Error), (No_Sign_Change, Error));

         when Non_Finite_Value =>
            return ((Non_Finite_Value, Error), (Non_Finite_Value, Error));

         when Invalid_Input    =>
            return ((Invalid_Input, Error), (Invalid_Input, Error));

         when Iteration_Limit  =>
            return ((Iteration_Limit, Error), (Iteration_Limit, Error));
      end case;
   end Execute;
   function Expand_Bracket
     (A, B, Factor : Real; Max_Steps : U32) return R.Bracket_Outcome
   is
      function Wrapper (X : Real) return Values;
      function Wrapper (X : Real) return Values is
         V : Values;
      begin
         V := (F (X), 0.0, 0.0);
         return V;
      end Wrapper;
   begin
      return
        Execute
          (8,
           Wrapper'Unrestricted_Access,
           A,
           B,
           Factor,
           R.Default_Options,
           Max_Steps)
          .Bracket;
   end Expand_Bracket;
   function Halley
     (A, B, X0 : Real; O : R.Options := R.Default_Options)
      return R.Root_Outcome
   is
      function Wrapper (X : Real) return Values;
      function Wrapper (X : Real) return Values is
         V : Values;
      begin
         V := (0.0, 0.0, 0.0);
         F (X, V.V, V.D, V.DD);
         return V;
      end Wrapper;
   begin
      return Execute (7, Wrapper'Unrestricted_Access, A, B, X0, O).Root;
   end Halley;
   function ITP
     (A, B : Real; O : R.Options := R.Default_Options) return R.Root_Outcome
   is
      function Wrapper (X : Real) return Values;
      function Wrapper (X : Real) return Values is
         V : Values;
      begin
         V := (F (X), 0.0, 0.0);
         return V;
      end Wrapper;
   begin
      return Execute (4, Wrapper'Unrestricted_Access, A, B, 0.0, O).Root;
   end ITP;
   function Newton
     (A, B, X0 : Real; O : R.Options := R.Default_Options)
      return R.Root_Outcome
   is
      function Wrapper (X : Real) return Values;
      function Wrapper (X : Real) return Values is
         V : Values;
      begin
         V := (0.0, 0.0, 0.0);
         F (X, V.V, V.D);
         return V;
      end Wrapper;
   begin
      return Execute (6, Wrapper'Unrestricted_Access, A, B, X0, O).Root;
   end Newton;
   function Ridders
     (A, B : Real; O : R.Options := R.Default_Options) return R.Root_Outcome
   is
      function Wrapper (X : Real) return Values;
      function Wrapper (X : Real) return Values is
         V : Values;
      begin
         V := (F (X), 0.0, 0.0);
         return V;
      end Wrapper;
   begin
      return Execute (5, Wrapper'Unrestricted_Access, A, B, 0.0, O).Root;
   end Ridders;
   function TOMS748
     (A, B : Real; O : R.Options := R.Default_Options) return R.Root_Outcome
   is
      function Wrapper (X : Real) return Values;
      function Wrapper (X : Real) return Values is
         V : Values;
      begin
         V := (F (X), 0.0, 0.0);
         return V;
      end Wrapper;
   begin
      return Execute (2, Wrapper'Unrestricted_Access, A, B, 0.0, O).Root;
   end TOMS748;
   function Trampoline0 (X : F64; Ctx : System.Address) return F64 is
   begin
      return F64 (Eval (Real (X), Ctx).V);
   end Trampoline0;
   function Trampoline0_F32 (X : F32; Ctx : System.Address) return F32 is
   begin
      return F32 (Eval (Real (X), Ctx).V);
   end Trampoline0_F32;
   procedure Trampoline1 (X : F64; Ctx : System.Address; V, D : access F64) is
      E : constant Values := Eval (Real (X), Ctx);
   begin
      V.all := F64 (E.V);
      D.all := F64 (E.D);
   end Trampoline1;
   procedure Trampoline1_F32 (X : F32; Ctx : System.Address; V, D : access F32)
   is
      E : constant Values := Eval (Real (X), Ctx);
   begin
      V.all := F32 (E.V);
      D.all := F32 (E.D);
   end Trampoline1_F32;
   procedure Trampoline2 (X : F64; Ctx : System.Address; V, D, DD : access F64)
   is
      E : constant Values := Eval (Real (X), Ctx);
   begin
      V.all := F64 (E.V);
      D.all := F64 (E.D);
      DD.all := F64 (E.DD);
   end Trampoline2;
   procedure Trampoline2_F32
     (X : F32; Ctx : System.Address; V, D, DD : access F32)
   is
      E : constant Values := Eval (Real (X), Ctx);
   begin
      V.all := F32 (E.V);
      D.all := F32 (E.D);
      DD.all := F32 (E.DD);
   end Trampoline2_F32;
end Ricemath_Roots_C.Generic_Solvers;

package body Ricemath_Roots_C.Solvers
  with SPARK_Mode => Off
is
   --  Library-level C callback instances are outside SPARK.
end Ricemath_Roots_C.Solvers;
