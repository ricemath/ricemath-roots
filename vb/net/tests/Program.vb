' Console tests of the Visual Basic use of RiceMath.Roots. Exit code 0 when all pass, 1 on any failure.
' Usage: <dll> <catalog_results.tsv> <header> <vb page> <C library built with the catalog feature>
Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Runtime.InteropServices
Imports System.Text.RegularExpressions
Imports RiceMath.Roots

<UnmanagedFunctionPointer(CallingConvention.Cdecl)>
Delegate Sub Fd2(x As Double, ctx As IntPtr, ByRef value As Double, ByRef d1 As Double, ByRef d2 As Double)

Module Tests
    Private failures As Integer
    Private evaluator As Fd2 = Nothing
    Private ReadOnly contexts As New Dictionary(Of Integer, IntPtr)

    Private Sub Check(ok As Boolean, what As String)
        If Not ok Then
            failures += 1
            Console.Error.WriteLine("FAIL: " & what)
        End If
    End Sub

    Private Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine("ok " & name)
        Catch e As Exception
            failures += 1
            Console.Error.WriteLine("FAIL: " & name & ": " & e.ToString())
        End Try
    End Sub

    Private Function Parse(s As String) As Double
        Return Double.Parse(s, CultureInfo.InvariantCulture)
    End Function

    Private Function Evaluate(index As Integer, x As Double) As (Value As Double, D1 As Double, D2 As Double)
        If Not contexts.ContainsKey(index) Then
            Dim p = Marshal.AllocHGlobal(4)
            Marshal.WriteInt32(p, index)
            contexts(index) = p
        End If
        Dim v, d1, d2 As Double
        evaluator(x, contexts(index), v, d1, d2)
        Return (v, d1, d2)
    End Function

    Private Function FromBits(s As String, isSingle As Boolean) As Double
        If isSingle Then
            Return BitConverter.UInt32BitsToSingle(UInteger.Parse(s, NumberStyles.HexNumber, CultureInfo.InvariantCulture))
        End If
        Return BitConverter.UInt64BitsToDouble(ULong.Parse(s, NumberStyles.HexNumber, CultureInfo.InvariantCulture))
    End Function

    Private Function Throws(Of T As Exception)(a As Action) As T
        Try
            a()
        Catch e As T
            Return e
        End Try
        Throw New InvalidOperationException("no " & GetType(T).Name)
    End Function

    Private Sub HeaderCoverage(headerPath As String, pagePath As String)
        Dim header = File.ReadAllText(headerPath)
        Dim tablePath = If(Environment.GetEnvironmentVariable("RICEMATH_ROOTS_COVERAGE_TABLE"),
            Path.Combine(Path.GetDirectoryName(headerPath), "..", "..", "docs", "language-coverage.md"))
        Dim table = File.ReadAllText(tablePath)
        Dim methods = GetType(Roots).GetMethods(BindingFlags.Public Or BindingFlags.Static)
        Dim count = 0
        For Each m As Match In Regex.Matches(header, "^(?:const char \*|u?int32_t )(rm_roots_\w+)\(", RegexOptions.Multiline)
            Dim c = m.Groups(1).Value
            count += 1
            Dim isSingle = c.EndsWith("_f32", StringComparison.Ordinal)
            Dim core = c.Substring("rm_roots_".Length)
            If isSingle Then core = core.Substring(0, core.Length - 4)
            If core.EndsWith("_detail", StringComparison.Ordinal) Then core = core.Substring(0, core.Length - 7)
            Dim name = String.Concat(core.Split("_"c).Select(Function(p) Char.ToUpperInvariant(p(0)) & p.Substring(1)))
            If isSingle AndAlso core.EndsWith("options_default", StringComparison.Ordinal) Then name &= "F32"
            Dim found = methods.Any(Function(x) x.Name = name AndAlso (Not isSingle OrElse core.EndsWith("options_default", StringComparison.Ordinal) _
                OrElse x.GetParameters().Any(Function(p) p.ParameterType Is GetType(Single) OrElse p.ParameterType Is GetType(Single()))))
            Dim listed = Regex.IsMatch(table, "^\|\s*Visual Basic\s*\|\s*`?" & c & "`?\s*\|", RegexOptions.Multiline)
            Check(found OrElse listed, c & " has no method " & name & " and no line in docs/language-coverage.md")
        Next
        Check(count > 0, "no function found in the header")
    End Sub

    Private Sub Replay(catalogPath As String, headerPath As String)
        Dim fixtures = Path.Combine(Path.GetDirectoryName(headerPath), "..", "..", "tests", "fixtures")
        Dim index As New Dictionary(Of String, Integer)
        Dim catalog = File.ReadAllLines(catalogPath)
        Dim catalogLines = 0
        For Each line In catalog
            Dim f = line.Split(vbTab(0))
            If f(0) = "P" Then
                index(f(2)) = Integer.Parse(f(1), CultureInfo.InvariantCulture)
                catalogLines += 1
            End If
        Next
        Check(index.Count = catalogLines, "catalog size " & index.Count.ToString(CultureInfo.InvariantCulture))
        Check(catalogLines > 0, "no catalog line")
        Dim solves = 0, rows = 0
        Dim names = {"Bisect", "Brent", "Toms748", "Chandrupatla", "Itp", "Ridders", "Newton", "Halley"}
        For Each isSingle In {False, True}
            Dim file = Path.Combine(fixtures, If(isSingle, "problems_f32.tsv", "problems.tsv"))
            For Each line In System.IO.File.ReadAllLines(file)
                If line.StartsWith("#"c) OrElse line.StartsWith("id" & vbTab, StringComparison.Ordinal) Then Continue For
                Dim row = line.Split(vbTab(0))
                Dim idx = index(row(0))
                Dim a = Parse(row(3)), b = Parse(row(4)), root = Parse(row(6)), h = Parse(row(10))
                For Each method In names
                    Dim x0 As Double = 0
                    If method = "Newton" OrElse method = "Halley" Then
                        If row(5) = "-" Then Continue For
                        x0 = Parse(row(5))
                        If Not Double.IsFinite(Evaluate(idx, x0).D1) Then Continue For
                    End If
                    Dim x, v, lo, hi As Double
                    Dim stopReason As StopReason, evaluations As UInteger
                    If isSingle Then
                        Dim r = SolveF32(method, idx, CSng(a), CSng(b), CSng(x0))
                        x = r.Root : v = r.Value : lo = r.Lo : hi = r.Hi : stopReason = r.Stop : evaluations = r.Evaluations
                    Else
                        Dim r = SolveF64(method, idx, a, b, x0)
                        x = r.Root : v = r.Value : lo = r.Lo : hi = r.Hi : stopReason = r.Stop : evaluations = r.Evaluations
                    End If
                    Dim ctx = row(0) & " " & method & If(isSingle, " f32", " f64")
                    Check(Double.IsFinite(x) AndAlso lo <= x AndAlso x <= hi, ctx & " bracket")
                    Dim expected = Evaluate(idx, x).Value
                    If isSingle Then expected = CSng(expected)
                    Check(BitConverter.DoubleToInt64Bits(v) = BitConverter.DoubleToInt64Bits(expected), ctx & " value")
                    Dim width = If(stopReason = StopReason.ExactZero, 0.0, hi - lo)
                    Dim slack As Double = If(isSingle,
                        2.0 * (CDbl(MathF.BitIncrement(MathF.Abs(CSng(root)))) - MathF.Abs(CSng(root))),
                        2.0 * (Math.BitIncrement(Math.Abs(root)) - Math.Abs(root)))
                    Check(Math.Abs(x - root) <= width + h + slack, ctx & " oracle")
                    Check(evaluations > 0UI, ctx & " counts")
                    solves += 1
                Next
                rows += 1
            Next
        Next
        Check(rows = 397 AndAlso solves > 2400, "replay completeness " & rows.ToString(CultureInfo.InvariantCulture) & " " & solves.ToString(CultureInfo.InvariantCulture))
        Dim expansions = 0
        For Each line In catalog
            Dim f = line.Split(vbTab(0))
            If f(0) <> "E" Then Continue For
            Dim isSingle = f(1) = "f32"
            Dim idx = Integer.Parse(f(2), CultureInfo.InvariantCulture)
            Dim status = Integer.Parse(f(5), CultureInfo.InvariantCulture)
            Dim a = FromBits(f(3), isSingle), b = FromBits(f(4), isSingle)
            Try
                Dim got As Double(), ev As UInteger
                If isSingle Then
                    Dim r = Roots.ExpandBracket(Function(t As Single) CSng(Evaluate(idx, t).Value), CSng(a), CSng(b), 2.0F, 60UI)
                    got = {r.Lo, r.Hi, r.FLo, r.FHi} : ev = r.Evaluations
                Else
                    Dim r = Roots.ExpandBracket(Function(t As Double) Evaluate(idx, t).Value, a, b, 2.0, 60UI)
                    got = {r.Lo, r.Hi, r.FLo, r.FHi} : ev = r.Evaluations
                End If
                Check(status = 0, "unexpected expansion success " & idx.ToString(CultureInfo.InvariantCulture))
                For j = 0 To 3
                    Check(BitConverter.DoubleToInt64Bits(got(j)) = BitConverter.DoubleToInt64Bits(FromBits(f(6 + j), isSingle)), "expansion bits " & idx.ToString(CultureInfo.InvariantCulture))
                Next
                Check(ev = UInteger.Parse(f(10), CultureInfo.InvariantCulture), "expansion evaluations")
            Catch e As RootsException
                Check(CInt(e.Kind) = status, "expansion error " & e.Kind.ToString())
            End Try
            expansions += 1
        Next
        Check(expansions = 408, "expansion coverage " & expansions.ToString(CultureInfo.InvariantCulture))
        Console.WriteLine("replay: " & rows.ToString(CultureInfo.InvariantCulture) & " rows, " & solves.ToString(CultureInfo.InvariantCulture) & " solves, " & expansions.ToString(CultureInfo.InvariantCulture) & " expansions")
    End Sub

    Private Function SolveF64(method As String, idx As Integer, a As Double, b As Double, x0 As Double) As Result
        Dim f As Func(Of Double, Double) = Function(t) Evaluate(idx, t).Value
        Select Case method
            Case "Bisect" : Return Roots.Bisect(f, a, b)
            Case "Brent" : Return Roots.Brent(f, a, b)
            Case "Toms748" : Return Roots.Toms748(f, a, b)
            Case "Chandrupatla" : Return Roots.Chandrupatla(f, a, b)
            Case "Itp" : Return Roots.Itp(f, a, b)
            Case "Ridders" : Return Roots.Ridders(f, a, b)
            Case "Newton" : Return Roots.Newton(Function(t As Double) (Evaluate(idx, t).Value, Evaluate(idx, t).D1), a, b, x0)
            Case Else : Return Roots.Halley(Function(t As Double) Evaluate(idx, t), a, b, x0)
        End Select
    End Function

    Private Function SolveF32(method As String, idx As Integer, a As Single, b As Single, x0 As Single) As ResultF32
        Dim f As Func(Of Single, Single) = Function(t) CSng(Evaluate(idx, t).Value)
        Select Case method
            Case "Bisect" : Return Roots.Bisect(f, a, b)
            Case "Brent" : Return Roots.Brent(f, a, b)
            Case "Toms748" : Return Roots.Toms748(f, a, b)
            Case "Chandrupatla" : Return Roots.Chandrupatla(f, a, b)
            Case "Itp" : Return Roots.Itp(f, a, b)
            Case "Ridders" : Return Roots.Ridders(f, a, b)
            Case "Newton"
                Return Roots.Newton(Function(t As Single) (CSng(Evaluate(idx, t).Value), CSng(Evaluate(idx, t).D1)), a, b, x0)
            Case Else
                Return Roots.Halley(Function(t As Single) (CSng(Evaluate(idx, t).Value), CSng(Evaluate(idx, t).D1), CSng(Evaluate(idx, t).D2)), a, b, x0)
        End Select
    End Function

    Private Sub Errors()
        Dim e = Throws(Of RootsException)(Sub() Roots.Brent(Function(x As Double) x * x + 1.0, -1.0, 1.0))
        Check(e.Kind = ErrorKind.NoSignChange, "kind " & e.Kind.ToString())
        Check(e.Lo = -1 AndAlso e.Hi = 1 AndAlso e.FLo = 2 AndAlso e.FHi = 2, "bracket fields")
        Check(e.Message.Contains("NoSignChange", StringComparison.Ordinal), "message")
        Dim bad = Throws(Of RootsException)(Sub() Roots.Bisect(Function(x As Double) x, 1.0, -1.0, New Options(-1, 0, 10UI)))
        Check(bad.Kind = ErrorKind.InvalidInput AndAlso bad.Reason.Length > 0, "invalid input " & bad.Kind.ToString())
        Dim nan = Throws(Of RootsException)(Sub() Roots.Brent(Function(x As Double) Double.NaN, 0.0, 1.0))
        Check(nan.Kind = ErrorKind.NonFiniteValue, "nonfinite " & nan.Kind.ToString())
        Dim limit = Throws(Of RootsException)(Sub() Roots.Bisect(Function(x As Double) x - 0.3, 0.0, 1.0, New Options(0, 0, 2UI)))
        Check(limit.Kind = ErrorKind.IterationLimit AndAlso Double.IsFinite(limit.X), "iteration limit " & limit.Kind.ToString())
        Dim boom As New InvalidOperationException("boom")
        Dim caught = Throws(Of InvalidOperationException)(Sub() Roots.Brent(Function(x As Double) As Double
                                                                                 Throw boom
                                                                             End Function, 0.0, 1.0))
        Check(ReferenceEquals(caught, boom), "callback exception")
        Check(Roots.Brent(Function(x As Double) x - 0.25, 0.0, 1.0).Root = 0.25, "library works after a failure")
        Check(Roots.StatusName(ErrorKind.NoSignChange).Length > 0 AndAlso Roots.Version().Length > 0, "names")
    End Sub

    ' VB cannot name Span types, so each system function is a lambda whose parameter types come from the delegate.
    Private ReadOnly Rosen As SystemFunction = Function(x, o)
                                                   Dim v = x.ToArray()
                                                   (New Double() {10.0 * (v(1) - v(0) * v(0)), 1.0 - v(0)}).AsSpan().CopyTo(o)
                                                   Return True
                                               End Function

    Private ReadOnly RosenJac As SystemFunction = Function(x, o)
                                                      o(0) = -20.0 * x(0)
                                                      o(1) = 10.0
                                                      o(2) = -1.0
                                                      o(3) = 0.0
                                                      Return True
                                                  End Function

    Private ReadOnly Circle32 As SystemFunctionF32 = Function(x, o)
                                                         o(0) = x(0) * x(0) + x(1) * x(1) - 4.0F
                                                         o(1) = x(0) * x(1) - 1.0F
                                                         Return True
                                                     End Function

    Private ReadOnly CircleJac32 As SystemFunctionF32 = Function(x, o)
                                                            o(0) = 2.0F * x(0)
                                                            o(1) = 2.0F * x(1)
                                                            o(2) = x(1)
                                                            o(3) = x(0)
                                                            Return True
                                                        End Function

    Private ReadOnly Refuse As SystemFunction = Function(x, o) False

    Private Function Column(headerPath As String, name As String, col As Integer) As Double()
        Dim tsv = Path.Combine(Path.GetDirectoryName(headerPath), "..", "..", "tests", "systems_data", "systems.tsv")
        Dim row = File.ReadLines(tsv).Select(Function(l) l.Split(vbTab(0))).First(Function(c) c(0) = name)
        Return row(col).Split(";"c).Where(Function(t) t.Length > 0).Select(Function(t) Parse(t)).ToArray()
    End Function

    Private Function Close(a As Double(), b As Double(), tol As Double) As Boolean
        Return a.Length = b.Length AndAlso a.Zip(b, Function(p, q) Math.Abs(p - q) < tol).All(Function(t) t)
    End Function

    ' The reference systems of the Java and C# tests, solved through the C# methods, then the error cases.
    Private Sub Systems(headerPath As String)
        Dim options = Roots.SystemOptionsDefault()
        Check(options.MaxEvals > 0UI AndAlso options.FTol > 0, "default system options")
        Check(Roots.SystemWorkLen(2UI) = 30UI AndAlso Roots.SystemWorkLen(0UI) = 0UI, "system work length")
        Dim start = Column(headerPath, "rosenbrock", 2)
        Dim root = Column(headerPath, "rosenbrock", 4)
        Dim plain = Roots.SolveSystem(Rosen, start)
        Dim withJac = Roots.SolveSystemWithJacobian(Rosen, RosenJac, start)
        Check(Close(plain.X, root, 1.0E-9), "rosenbrock root")
        Check(Close(withJac.X, root, 1.0E-9) AndAlso withJac.JacobianEvaluations > 0UI, "rosenbrock jacobian root")
        Dim c64 = Column(headerPath, "circle_hyperbola", 4)
        Dim s32 = Column(headerPath, "circle_hyperbola", 2).Select(Function(v) CSng(v)).ToArray()
        Dim r32 = Roots.SolveSystem(Circle32, s32)
        Dim j32 = Roots.SolveSystemWithJacobian(Circle32, CircleJac32, s32, Roots.SystemOptionsDefaultF32())
        For i = 0 To 1
            Check(Math.Abs(r32.X(i) - c64(i)) < 0.001, "circle f32 root")
            Check(Math.Abs(j32.X(i) - c64(i)) < 0.001, "circle f32 jacobian root")
        Next
        Dim refused = Throws(Of RootsException)(Sub() Roots.SolveSystem(Refuse, {1.0, 1.0}))
        Check(refused.Kind = ErrorKind.InvalidInput, "refused point kind " & refused.Kind.ToString())
        Dim empty = Throws(Of RootsException)(Sub() Roots.SolveSystem(Rosen, New Double() {}))
        Check(empty.Kind = ErrorKind.InvalidInput, "start of length 0 names the kind")
        Dim boom As New InvalidOperationException("callback")
        Dim caught = Throws(Of InvalidOperationException)(Sub() Roots.SolveSystem(Function(x, o) As Boolean
                                                                                       Throw boom
                                                                                   End Function, {1.0, 1.0}))
        Check(ReferenceEquals(caught, boom), "system callback exception")
        Check(Roots.SolveSystem(Rosen, start).Residual < 1.0E-6, "library works after a failure")
    End Sub

    Function Main(args As String()) As Integer
        Dim catalogPath = args(0), headerPath = args(1), pagePath = args(2), libPath = args(3)
        Environment.SetEnvironmentVariable("RICEMATH_ROOTS_LIB", libPath)
        Dim library = NativeLibrary.Load(libPath)
        evaluator = Marshal.GetDelegateForFunctionPointer(Of Fd2)(NativeLibrary.GetExport(library, "rm_roots_catalog_fd2"))
        Run("header coverage", Sub() HeaderCoverage(headerPath, pagePath))
        Run("replay of the fixtures and the C catalog", Sub() Replay(catalogPath, headerPath))
        Run("errors carry kind and fields", AddressOf Errors)
        Run("systems of equations", Sub() Systems(headerPath))
        Console.WriteLine(If(failures = 0, "Visual Basic tests passed", "Visual Basic tests failed: " & failures.ToString(CultureInfo.InvariantCulture)))
        Return If(failures = 0, 0, 1)
    End Function
End Module
