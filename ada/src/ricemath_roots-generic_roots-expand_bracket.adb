separate (Ricemath_Roots.Generic_Roots)
function Expand_Bracket
  (A, B, Factor : Real; Max_Steps : Interfaces.Unsigned_32)
   return Bracket_Outcome
is
   use Ops;
   procedure Begin_Run is new Start (F);
   S      : Bracket_Info;
   Done   : Boolean;
   R      : Root_Outcome;
   Centre : Real;
   Out_R  : Bracket_Outcome;
   Fin    : Boolean := False;
   J      : Interfaces.Unsigned_32 := 0;
begin
   if not Is_Finite (Factor) or else Factor <= 1.0 then
      return_Placeholder : null;
   end if;
end Expand_Bracket;
