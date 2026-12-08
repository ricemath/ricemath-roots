separate (Ricemath_Roots.Generic_Roots)
function Inverse_Cubic (Px, Py : Quad) return Real is
   use Ops;
   Scale : constant Real :=
     Fmax (Fmax (abs Py (0), abs Py (1)), Fmax (abs Py (2), abs Py (3)));
   Y     : constant Quad := [for V of Py => V / Scale];
   Xs    : Quad := Px;
   Dy    : Real;
   Bad   : Boolean := False;
begin
   for Order in 1 .. 3 loop
      for J in 0 .. 3 - Order loop
         if not Bad then
            Dy := Y (J + Order) - Y (J);
            if abs Dy <= 32.0 * Epsilon * Fmax (abs Y (J), abs Y (J + Order))
            then
               Bad := True;
            else
               Xs (J) := Xs (J) + (Xs (J) - Xs (J + 1)) * (Y (J) / Dy);
            end if;
         end if;
      end loop;
   end loop;
   return (if Bad then Real'Invalid_Value else Xs (0));
end Inverse_Cubic;
