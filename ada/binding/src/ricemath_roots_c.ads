with Interfaces.C, Interfaces.C.Strings, Interfaces;
with System;

package Ricemath_Roots_C
  with SPARK_Mode => Off
is
   --  C addresses and foreign code are outside SPARK.
   subtype I32 is Interfaces.Integer_32;
   subtype U32 is Interfaces.Unsigned_32;
   subtype F64 is Interfaces.C.double;
   subtype F32 is Interfaces.C.C_float;
   Rm_Roots_Ok               : constant I32 := 0;
   Rm_Roots_No_Sign_Change   : constant I32 := 1;
   Rm_Roots_Non_Finite_Value : constant I32 := 2;
   Rm_Roots_Invalid_Input    : constant I32 := 3;
   Rm_Roots_Iteration_Limit  : constant I32 := 4;
   Rm_Roots_Null_Pointer     : constant I32 := 5;
   Rm_Roots_Panic            : constant I32 := 6;
   Rm_Roots_Unknown_Error    : constant I32 := 7;
   Rm_Roots_Stop_None        : constant I32 := 0;
   Rm_Roots_Stop_Exact_Zero  : constant I32 := 1;
   Rm_Roots_Stop_Tolerance   : constant I32 := 2;
   Rm_Roots_Stop_No_Progress : constant I32 := 3;
   type Rm_Roots_Options is record
      Xtol, Rtol : F64;
      Max_Iter   : U32;
   end record
   with Convention => C_Pass_By_Copy;
   type Rm_Roots_Result is record
      Root, Value, Lo, Hi     : F64;
      Iterations, Evaluations : U32;
      Stop                    : I32;
   end record
   with Convention => C_Pass_By_Copy;
   type Rm_Roots_Bracket is record
      Lo, Hi, F_Lo, F_Hi : F64;
      Evaluations        : U32;
   end record
   with Convention => C_Pass_By_Copy;
   type Rm_Roots_Error is record
      Status                       : I32;
      X, Value, Lo, Hi, F_Lo, F_Hi : F64;
      Reason                       : Interfaces.C.char_array (0 .. 63);
   end record
   with Convention => C_Pass_By_Copy;
   type Rm_Roots_Fn is
     access function (X : F64; Ctx : System.Address) return F64;
   pragma Convention (C, Rm_Roots_Fn);
   type Rm_Roots_Fn_D1 is
     access procedure (X : F64; Ctx : System.Address; Value, D1 : access F64);
   pragma Convention (C, Rm_Roots_Fn_D1);
   type Rm_Roots_Fn_D2 is
     access procedure
       (X : F64; Ctx : System.Address; Value, D1, D2 : access F64);
   pragma Convention (C, Rm_Roots_Fn_D2);
   type Rm_Roots_Options_F32 is record
      Xtol, Rtol : F32;
      Max_Iter   : U32;
   end record
   with Convention => C_Pass_By_Copy;
   type Rm_Roots_Result_F32 is record
      Root, Value, Lo, Hi     : F32;
      Iterations, Evaluations : U32;
      Stop                    : I32;
   end record
   with Convention => C_Pass_By_Copy;
   type Rm_Roots_Bracket_F32 is record
      Lo, Hi, F_Lo, F_Hi : F32;
      Evaluations        : U32;
   end record
   with Convention => C_Pass_By_Copy;
   type Rm_Roots_Error_F32 is record
      Status                       : I32;
      X, Value, Lo, Hi, F_Lo, F_Hi : F32;
      Reason                       : Interfaces.C.char_array (0 .. 63);
   end record
   with Convention => C_Pass_By_Copy;
   type Rm_Roots_Fn_F32 is
     access function (X : F32; Ctx : System.Address) return F32;
   pragma Convention (C, Rm_Roots_Fn_F32);
   type Rm_Roots_Fn_D1_F32 is
     access procedure (X : F32; Ctx : System.Address; Value, D1 : access F32);
   pragma Convention (C, Rm_Roots_Fn_D1_F32);
   type Rm_Roots_Fn_D2_F32 is
     access procedure
       (X : F32; Ctx : System.Address; Value, D1, D2 : access F32);
   pragma Convention (C, Rm_Roots_Fn_D2_F32);
   function Rm_Roots_Options_Default
     (Output : access Rm_Roots_Options) return I32
   with Import, Convention => C, External_Name => "rm_roots_options_default";
   function Rm_Roots_Options_Default_F32
     (Output : access Rm_Roots_Options_F32) return I32
   with
     Import,
     Convention    => C,
     External_Name => "rm_roots_options_default_f32";
   function Rm_Roots_Bisect
     (F       : Rm_Roots_Fn;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result) return I32
   with Import, Convention => C, External_Name => "rm_roots_bisect";
   function Rm_Roots_Bisect_F32
     (F       : Rm_Roots_Fn_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32) return I32
   with Import, Convention => C, External_Name => "rm_roots_bisect_f32";
   function Rm_Roots_Brent
     (F       : Rm_Roots_Fn;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result) return I32
   with Import, Convention => C, External_Name => "rm_roots_brent";
   function Rm_Roots_Brent_F32
     (F       : Rm_Roots_Fn_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32) return I32
   with Import, Convention => C, External_Name => "rm_roots_brent_f32";
   function Rm_Roots_Toms748
     (F       : Rm_Roots_Fn;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result) return I32
   with Import, Convention => C, External_Name => "rm_roots_toms748";
   function Rm_Roots_Toms748_F32
     (F       : Rm_Roots_Fn_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32) return I32
   with Import, Convention => C, External_Name => "rm_roots_toms748_f32";
   function Rm_Roots_Chandrupatla
     (F       : Rm_Roots_Fn;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result) return I32
   with Import, Convention => C, External_Name => "rm_roots_chandrupatla";
   function Rm_Roots_Chandrupatla_F32
     (F       : Rm_Roots_Fn_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32) return I32
   with Import, Convention => C, External_Name => "rm_roots_chandrupatla_f32";
   function Rm_Roots_Itp
     (F       : Rm_Roots_Fn;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result) return I32
   with Import, Convention => C, External_Name => "rm_roots_itp";
   function Rm_Roots_Itp_F32
     (F       : Rm_Roots_Fn_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32) return I32
   with Import, Convention => C, External_Name => "rm_roots_itp_f32";
   function Rm_Roots_Ridders
     (F       : Rm_Roots_Fn;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result) return I32
   with Import, Convention => C, External_Name => "rm_roots_ridders";
   function Rm_Roots_Ridders_F32
     (F       : Rm_Roots_Fn_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32) return I32
   with Import, Convention => C, External_Name => "rm_roots_ridders_f32";
   function Rm_Roots_Newton
     (F       : Rm_Roots_Fn_D1;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      X0      : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result) return I32
   with Import, Convention => C, External_Name => "rm_roots_newton";
   function Rm_Roots_Newton_F32
     (F       : Rm_Roots_Fn_D1_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      X0      : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32) return I32
   with Import, Convention => C, External_Name => "rm_roots_newton_f32";
   function Rm_Roots_Halley
     (F       : Rm_Roots_Fn_D2;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      X0      : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result) return I32
   with Import, Convention => C, External_Name => "rm_roots_halley";
   function Rm_Roots_Halley_F32
     (F       : Rm_Roots_Fn_D2_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      X0      : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32) return I32
   with Import, Convention => C, External_Name => "rm_roots_halley_f32";
   function Rm_Roots_Expand_Bracket
     (F         : Rm_Roots_Fn;
      Ctx       : System.Address;
      A         : F64;
      B         : F64;
      Factor    : F64;
      Max_Steps : U32;
      Output    : access Rm_Roots_Bracket) return I32
   with Import, Convention => C, External_Name => "rm_roots_expand_bracket";
   function Rm_Roots_Expand_Bracket_F32
     (F         : Rm_Roots_Fn_F32;
      Ctx       : System.Address;
      A         : F32;
      B         : F32;
      Factor    : F32;
      Max_Steps : U32;
      Output    : access Rm_Roots_Bracket_F32) return I32
   with
     Import,
     Convention    => C,
     External_Name => "rm_roots_expand_bracket_f32";
   function Rm_Roots_Bisect_Detail
     (F       : Rm_Roots_Fn;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result;
      Detail  : access Rm_Roots_Error) return I32
   with Import, Convention => C, External_Name => "rm_roots_bisect_detail";
   function Rm_Roots_Bisect_Detail_F32
     (F       : Rm_Roots_Fn_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32;
      Detail  : access Rm_Roots_Error_F32) return I32
   with Import, Convention => C, External_Name => "rm_roots_bisect_detail_f32";
   function Rm_Roots_Brent_Detail
     (F       : Rm_Roots_Fn;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result;
      Detail  : access Rm_Roots_Error) return I32
   with Import, Convention => C, External_Name => "rm_roots_brent_detail";
   function Rm_Roots_Brent_Detail_F32
     (F       : Rm_Roots_Fn_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32;
      Detail  : access Rm_Roots_Error_F32) return I32
   with Import, Convention => C, External_Name => "rm_roots_brent_detail_f32";
   function Rm_Roots_Toms748_Detail
     (F       : Rm_Roots_Fn;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result;
      Detail  : access Rm_Roots_Error) return I32
   with Import, Convention => C, External_Name => "rm_roots_toms748_detail";
   function Rm_Roots_Toms748_Detail_F32
     (F       : Rm_Roots_Fn_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32;
      Detail  : access Rm_Roots_Error_F32) return I32
   with
     Import,
     Convention    => C,
     External_Name => "rm_roots_toms748_detail_f32";
   function Rm_Roots_Chandrupatla_Detail
     (F       : Rm_Roots_Fn;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result;
      Detail  : access Rm_Roots_Error) return I32
   with
     Import,
     Convention    => C,
     External_Name => "rm_roots_chandrupatla_detail";
   function Rm_Roots_Chandrupatla_Detail_F32
     (F       : Rm_Roots_Fn_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32;
      Detail  : access Rm_Roots_Error_F32) return I32
   with
     Import,
     Convention    => C,
     External_Name => "rm_roots_chandrupatla_detail_f32";
   function Rm_Roots_Itp_Detail
     (F       : Rm_Roots_Fn;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result;
      Detail  : access Rm_Roots_Error) return I32
   with Import, Convention => C, External_Name => "rm_roots_itp_detail";
   function Rm_Roots_Itp_Detail_F32
     (F       : Rm_Roots_Fn_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32;
      Detail  : access Rm_Roots_Error_F32) return I32
   with Import, Convention => C, External_Name => "rm_roots_itp_detail_f32";
   function Rm_Roots_Ridders_Detail
     (F       : Rm_Roots_Fn;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result;
      Detail  : access Rm_Roots_Error) return I32
   with Import, Convention => C, External_Name => "rm_roots_ridders_detail";
   function Rm_Roots_Ridders_Detail_F32
     (F       : Rm_Roots_Fn_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32;
      Detail  : access Rm_Roots_Error_F32) return I32
   with
     Import,
     Convention    => C,
     External_Name => "rm_roots_ridders_detail_f32";
   function Rm_Roots_Newton_Detail
     (F       : Rm_Roots_Fn_D1;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      X0      : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result;
      Detail  : access Rm_Roots_Error) return I32
   with Import, Convention => C, External_Name => "rm_roots_newton_detail";
   function Rm_Roots_Newton_Detail_F32
     (F       : Rm_Roots_Fn_D1_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      X0      : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32;
      Detail  : access Rm_Roots_Error_F32) return I32
   with Import, Convention => C, External_Name => "rm_roots_newton_detail_f32";
   function Rm_Roots_Halley_Detail
     (F       : Rm_Roots_Fn_D2;
      Ctx     : System.Address;
      A       : F64;
      B       : F64;
      X0      : F64;
      Options : access Rm_Roots_Options;
      Output  : access Rm_Roots_Result;
      Detail  : access Rm_Roots_Error) return I32
   with Import, Convention => C, External_Name => "rm_roots_halley_detail";
   function Rm_Roots_Halley_Detail_F32
     (F       : Rm_Roots_Fn_D2_F32;
      Ctx     : System.Address;
      A       : F32;
      B       : F32;
      X0      : F32;
      Options : access Rm_Roots_Options_F32;
      Output  : access Rm_Roots_Result_F32;
      Detail  : access Rm_Roots_Error_F32) return I32
   with Import, Convention => C, External_Name => "rm_roots_halley_detail_f32";
   function Rm_Roots_Expand_Bracket_Detail
     (F         : Rm_Roots_Fn;
      Ctx       : System.Address;
      A         : F64;
      B         : F64;
      Factor    : F64;
      Max_Steps : U32;
      Output    : access Rm_Roots_Bracket;
      Detail    : access Rm_Roots_Error) return I32
   with
     Import,
     Convention    => C,
     External_Name => "rm_roots_expand_bracket_detail";
   function Rm_Roots_Expand_Bracket_Detail_F32
     (F         : Rm_Roots_Fn_F32;
      Ctx       : System.Address;
      A         : F32;
      B         : F32;
      Factor    : F32;
      Max_Steps : U32;
      Output    : access Rm_Roots_Bracket_F32;
      Detail    : access Rm_Roots_Error_F32) return I32
   with
     Import,
     Convention    => C,
     External_Name => "rm_roots_expand_bracket_detail_f32";
   function Rm_Roots_Status_Name
     (Status : I32) return Interfaces.C.Strings.chars_ptr
   with Import, Convention => C, External_Name => "rm_roots_status_name";
   function Rm_Roots_Version return Interfaces.C.Strings.chars_ptr
   with Import, Convention => C, External_Name => "rm_roots_version";
end Ricemath_Roots_C;
