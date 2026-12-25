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
        ' Two equations: x*x + y*y = 4 and x*y = 1. VB cannot index a Span, so the function reads and writes arrays.
        Dim f As SystemFunction = Function(x, o)
                                      Dim v = x.ToArray()
                                      Call (New Double() {v(0) * v(0) + v(1) * v(1) - 4.0, v(0) * v(1) - 1.0}).AsSpan().CopyTo(o)
                                      Return True
                                  End Function
        Dim jac As SystemFunction = Function(x, o)
                                        Dim v = x.ToArray()
                                        Call (New Double() {2.0 * v(0), 2.0 * v(1), v(1), v(0)}).AsSpan().CopyTo(o)
                                        Return True
                                    End Function
        Dim plain = Roots.SolveSystem(f, {2.0, 0.5})
        Dim withJacobian = Roots.SolveSystemWithJacobian(f, jac, {2.0, 0.5})
        Console.WriteLine("x = " & plain.X(0).ToString("F6", CultureInfo.InvariantCulture) & ", y = " & plain.X(1).ToString("F6", CultureInfo.InvariantCulture))
        Console.WriteLine("x = " & withJacobian.X(0).ToString("F6", CultureInfo.InvariantCulture) & ", y = " & withJacobian.X(1).ToString("F6", CultureInfo.InvariantCulture))
    End Sub
End Module
