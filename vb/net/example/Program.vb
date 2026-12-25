Imports System
Imports System.Globalization
Imports RiceMath.Roots

Module Example
    Sub Main()
        Dim result = Roots.Brent(Function(x As Double) x * x - 2.0, 0.0, 2.0)
        Console.WriteLine("root = " & result.Root.ToString("F10", CultureInfo.InvariantCulture))
        Try
            Roots.Brent(Function(x As Double) x * x + 1.0, -1.0, 1.0)
        Catch ex As RootsException
            Console.WriteLine(ex.Kind.ToString())
            Console.WriteLine(ex.Lo.ToString(CultureInfo.InvariantCulture) & " " & ex.Hi.ToString(CultureInfo.InvariantCulture))
        End Try
    End Sub
End Module
