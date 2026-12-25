import Foundation
import RiceMathRoots
import XCTest

#if canImport(Glibc)
import Glibc
#elseif canImport(Darwin)
import Darwin
#endif

/// Paths come from the environment of the gate: RICEMATH_ROOTS_REPO (the repository folder),
/// RICEMATH_ROOTS_CATALOG (the table of the catalog) and RICEMATH_ROOTS_LIB (the library built with the catalog).
private struct TestSetupError: Error, CustomStringConvertible {
    let description: String
}

private func env(_ name: String) throws -> String {
    guard let v = ProcessInfo.processInfo.environment[name] else { throw TestSetupError(description: "\(name) is not set") }
    return v
}

private typealias Fd2 = @convention(c) (Double, UnsafeMutableRawPointer?, UnsafeMutablePointer<Double>?,
                                        UnsafeMutablePointer<Double>?, UnsafeMutablePointer<Double>?) -> Void

private struct Catalog {
    let fd2: Fd2
    let index: [String: Int32]
    let lines: [[Substring]]

    init() throws {
        guard let lib = dlopen(try env("RICEMATH_ROOTS_LIB"), RTLD_NOW), let sym = dlsym(lib, "rm_roots_catalog_fd2")
        else { throw TestSetupError(description: "no catalog library") }
        fd2 = unsafeBitCast(sym, to: Fd2.self)
        let text = try String(contentsOfFile: try env("RICEMATH_ROOTS_CATALOG"), encoding: .utf8)
        lines = text.split(separator: "\n").map { $0.split(separator: "\t", omittingEmptySubsequences: false) }
        var map: [String: Int32] = [:]
        for f in lines where f[0] == "P" { map[String(f[2])] = Int32(f[1])! }
        index = map
    }

    func eval(_ i: Int32, _ x: Double) -> (Double, Double, Double) {
        var v = 0.0, d1 = 0.0, d2 = 0.0
        var ctx = i
        fd2(x, &ctx, &v, &d1, &d2)
        return (v, d1, d2)
    }
}

/// The residuals of the Rosenbrock system (a function, not a closure value, so that the tests can share it).
private func rosenbrockResiduals(_ x: [Double]) -> [Double] {
    [10 * (x[1] - x[0] * x[0]), 1 - x[0]]
}

final class RootsTests: XCTestCase {
    func testHeaderCoverage() throws {
        let repo = try env("RICEMATH_ROOTS_REPO")
        let header = try String(contentsOfFile: repo + "/capi/include/ricemath_roots.h", encoding: .utf8)
        let tablePath = ProcessInfo.processInfo.environment["RICEMATH_ROOTS_COVERAGE_TABLE"] ?? repo + "/docs/language-coverage.md"
        let table = try String(contentsOfFile: tablePath, encoding: .utf8)
        let src = try String(contentsOfFile: repo + "/swift/Sources/RiceMathRoots/Roots.swift", encoding: .utf8)
            + String(contentsOfFile: repo + "/swift/Sources/RiceMathRoots/Types.swift", encoding: .utf8)
        var count = 0
        for line in header.split(separator: "\n") {
            guard let r = line.range(of: #"rm_roots_\w+\("#, options: .regularExpression) else { continue }
            guard line.hasPrefix("int32_t ") || line.hasPrefix("const char *") else { continue }
            let c = String(line[r].dropLast())
            count += 1
            var core = String(c.dropFirst("rm_roots_".count))
            if core.hasSuffix("_f32") { core.removeLast(4) }
            if core.hasSuffix("_detail") { core.removeLast(7) }
            let parts = core.split(separator: "_").map(String.init)
            var name = parts[0] + parts.dropFirst().map { $0.prefix(1).uppercased() + $0.dropFirst() }.joined()
            if core == "options_default" { name = "defaultOptions" }
            let found = src.contains("func \(name)")
            let listed = table.range(of: "(?m)^\\|\\s*Swift\\s*\\|\\s*`?\(c)`?\\s*\\|", options: .regularExpression) != nil
            XCTAssertTrue(found || listed, "\(c): no function \(name) and no line in docs/language-coverage.md")
        }
        XCTAssertGreaterThan(count, 0, "no function found in the header")
    }

    func testReplayOfTheFixtures() throws {
        let cat = try Catalog()
        XCTAssertGreaterThan(cat.lines.filter { $0[0] == "P" }.count, 0, "no catalog line")
        XCTAssertEqual(cat.index.count, cat.lines.filter { $0[0] == "P" }.count)
        let fixtures = try env("RICEMATH_ROOTS_REPO") + "/tests/fixtures/"
        var rows = 0, solves = 0
        for single in [false, true] {
            let text = try String(contentsOfFile: fixtures + (single ? "problems_f32.tsv" : "problems.tsv"), encoding: .utf8)
            for line in text.split(separator: "\n") where !line.hasPrefix("#") && !line.hasPrefix("id\t") {
                let row = line.split(separator: "\t", omittingEmptySubsequences: false)
                let idx = cat.index[String(row[0])]!
                let a = Double(row[3])!, b = Double(row[4])!, root = Double(row[6])!, h = Double(row[10])!
                for method in ["bisect", "brent", "toms748", "chandrupatla", "itp", "ridders", "newton", "halley"] {
                    var x0 = 0.0
                    if method == "newton" || method == "halley" {
                        if row[5] == "-" { continue }
                        x0 = Double(row[5])!
                        if !cat.eval(idx, x0).1.isFinite { continue }
                    }
                    let r: (Double, Double, Double, Double, StopReason, UInt32)
                    if single {
                        let f: (Float) -> Float = { Float(cat.eval(idx, Double($0)).0) }
                        let d1: (Float) -> (Float, Float) = { let d = cat.eval(idx, Double($0)); return (Float(d.0), Float(d.1)) }
                        let d2: (Float) -> (Float, Float, Float) = {
                            let d = cat.eval(idx, Double($0)); return (Float(d.0), Float(d.1), Float(d.2))
                        }
                        let s: RootsResult<Float>
                        let (fa, fb, fx) = (Float(a), Float(b), Float(x0))
                        switch method {
                        case "bisect": s = try bisect(f, fa, fb)
                        case "brent": s = try brent(f, fa, fb)
                        case "toms748": s = try toms748(f, fa, fb)
                        case "chandrupatla": s = try chandrupatla(f, fa, fb)
                        case "itp": s = try itp(f, fa, fb)
                        case "ridders": s = try ridders(f, fa, fb)
                        case "newton": s = try newton(d1, fa, fb, fx)
                        default: s = try halley(d2, fa, fb, fx)
                        }
                        r = (Double(s.root), Double(s.value), Double(s.lo), Double(s.hi), s.stop, s.evaluations)
                    } else {
                        let f: (Double) -> Double = { cat.eval(idx, $0).0 }
                        let d1: (Double) -> (Double, Double) = { let d = cat.eval(idx, $0); return (d.0, d.1) }
                        let d2: (Double) -> (Double, Double, Double) = { cat.eval(idx, $0) }
                        let s: RootsResult<Double>
                        switch method {
                        case "bisect": s = try bisect(f, a, b)
                        case "brent": s = try brent(f, a, b)
                        case "toms748": s = try toms748(f, a, b)
                        case "chandrupatla": s = try chandrupatla(f, a, b)
                        case "itp": s = try itp(f, a, b)
                        case "ridders": s = try ridders(f, a, b)
                        case "newton": s = try newton(d1, a, b, x0)
                        default: s = try halley(d2, a, b, x0)
                        }
                        r = (s.root, s.value, s.lo, s.hi, s.stop, s.evaluations)
                    }
                    let ctx = "\(row[0]) \(method) \(single ? "f32" : "f64")"
                    XCTAssertTrue(r.0.isFinite && r.2 <= r.0 && r.0 <= r.3, ctx + " bracket")
                    var expected = cat.eval(idx, r.0).0
                    if single { expected = Double(Float(expected)) }
                    XCTAssertEqual(r.1.bitPattern, expected.bitPattern, ctx + " value")
                    let width = r.4 == .exactZero ? 0 : r.3 - r.2
                    let ulp = single ? Double(Float(abs(root)).ulp) : abs(root).ulp
                    XCTAssertLessThanOrEqual(abs(r.0 - root), width + h + 2 * ulp, ctx + " oracle")
                    XCTAssertGreaterThan(r.5, 0, ctx + " counts")
                    solves += 1
                }
                rows += 1
            }
        }
        XCTAssertEqual(rows, 397)
        XCTAssertGreaterThan(solves, 2400)
        var expansions = 0
        for f in cat.lines where f[0] == "E" {
            let single = f[1] == "f32"
            let idx = Int32(f[2])!
            let status = Int(f[5])!
            func bits(_ s: Substring) -> Double {
                single ? Double(Float(bitPattern: UInt32(s, radix: 16)!)) : Double(bitPattern: UInt64(s, radix: 16)!)
            }
            let a = bits(f[3]), b = bits(f[4])
            var got: [Double] = [], ev: UInt32 = 0
            do {
                if single {
                    let r = try expandBracket({ Float(cat.eval(idx, Double($0)).0) }, Float(a), Float(b), factor: 2, maxSteps: 60)
                    got = [Double(r.lo), Double(r.hi), Double(r.fLo), Double(r.fHi)]
                    ev = r.evaluations
                } else {
                    let r = try expandBracket({ cat.eval(idx, $0).0 }, a, b, factor: 2, maxSteps: 60)
                    got = [r.lo, r.hi, r.fLo, r.fHi]
                    ev = r.evaluations
                }
                XCTAssertEqual(status, 0, "unexpected expansion success \(idx)")
                for j in 0..<4 { XCTAssertEqual(got[j].bitPattern, bits(f[6 + j]).bitPattern, "expansion bits \(idx) \(j)") }
                XCTAssertEqual(ev, UInt32(f[10]))
            } catch let e as RootsError {
                XCTAssertEqual(e.kind, statusName(Int32(status)), "expansion error \(idx)")
            }
            expansions += 1
        }
        XCTAssertEqual(expansions, 408)
    }

    func testErrorsCarryKindAndFields() {
        XCTAssertThrowsError(try brent({ (x: Double) in x * x + 1 }, -1, 1)) {
            XCTAssertEqual($0 as? RootsError, .noSignChange(lo: -1, hi: 1, fLo: 2, fHi: 2))
            XCTAssertEqual(($0 as? RootsError)?.kind, "no_sign_change")
        }
        XCTAssertThrowsError(try bisect({ (x: Double) in x }, 1, -1, options: RootsOptions(xtol: -1, rtol: 0, maxIter: 10))) {
            guard case .invalidInput(let reason)? = $0 as? RootsError else { return XCTFail("kind") }
            XCTAssertFalse(reason.isEmpty)
        }
        XCTAssertThrowsError(try brent({ (_: Double) in Double.nan }, 0, 1)) {
            guard case .nonFiniteValue? = $0 as? RootsError else { return XCTFail("kind") }
        }
        XCTAssertThrowsError(try bisect({ (x: Double) in x - 0.3 }, 0, 1, options: RootsOptions(xtol: 0, rtol: 0, maxIter: 2))) {
            guard case .iterationLimit(let best, _, _)? = $0 as? RootsError else { return XCTFail("kind") }
            XCTAssertTrue(best.isFinite)
        }
        XCTAssertThrowsError(try brent({ (x: Float) in x * x + 1 }, -1, 1)) {
            XCTAssertEqual($0 as? RootsError, .noSignChange(lo: -1, hi: 1, fLo: 2, fHi: 2))
        }
        XCTAssertFalse(version().isEmpty)
        XCTAssertGreaterThan(defaultOptions(for: Double.self).maxIter, 0)
        XCTAssertGreaterThan(defaultOptions(for: Float.self).maxIter, 0)
    }

    func testCallbackErrorDoesNotCrossC() throws {
        struct Boom: Error, Equatable {}
        var calls = 0
        XCTAssertThrowsError(try brent({ (_: Double) -> Double in calls += 1; throw Boom() }, 0, 1)) {
            XCTAssertEqual($0 as? Boom, Boom())
        }
        XCTAssertEqual(calls, 1)
        XCTAssertThrowsError(try newton({ (_: Double) -> (Double, Double) in throw Boom() }, 0, 1, 0.5))
        XCTAssertThrowsError(try halley({ (_: Float) -> (Float, Float, Float) in throw Boom() }, 0, 1, 0.5))
        XCTAssertEqual(try brent({ (x: Double) in x - 0.25 }, 0, 1).root, 0.25)
    }

    /// One column of the reference file of the systems that the Java tests use.
    private func column(_ name: String, _ col: Int) throws -> [Double] {
        let text = try String(contentsOfFile: try env("RICEMATH_ROOTS_REPO") + "/tests/systems_data/systems.tsv", encoding: .utf8)
        for line in text.split(separator: "\n") {
            let c = line.split(separator: "\t", omittingEmptySubsequences: false)
            if c[0] == name { return c[col].split(separator: ";").map { Double($0)! } }
        }
        throw TestSetupError(description: "reference \(name) is missing")
    }

    private func close<T: RootsFloat>(_ a: [T], _ b: [Double], _ tol: Double) -> Bool {
        a.count == b.count && zip(a, b).allSatisfy { abs(Double($0) - $1) < tol }
    }

    func testSystemsReplayOfTheReferenceFile() throws {
        XCTAssertEqual(systemWorkLen(2), 30)
        XCTAssertEqual(systemWorkLen(0), 0)
        XCTAssertEqual(systemWorkLen(51), 0)
        let o: SystemOptions<Double> = systemOptionsDefault()
        XCTAssertGreaterThan(o.maxEvals, 0)
        XCTAssertGreaterThan(o.fTol, 0)
        XCTAssertNil(o.scale)
        XCTAssertGreaterThan(Double(systemOptionsDefault(for: Float.self).fTol), o.fTol)
        let start = try column("rosenbrock", 2), root = try column("rosenbrock", 4)
        let f: ([Double]) throws -> [Double] = { x in [10 * (x[1] - x[0] * x[0]), 1 - x[0]] }
        let jac: ([Double]) throws -> [Double] = { x in [-20 * x[0], 10, -1, 0] }
        let plain = try solveSystem(f, start, options: o)
        let with = try solveSystemWithJacobian(f, jac, start, options: o)
        XCTAssertTrue(close(plain.x, root, 1e-9))
        XCTAssertTrue(close(with.x, root, 1e-9))
        XCTAssertGreaterThan(with.jacobianEvaluations, 0)
        let c64 = try column("circle_hyperbola", 4), s0 = try column("circle_hyperbola", 2)
        let s32 = s0.map { Float($0) }
        let g: ([Float]) throws -> [Float] = { x in [x[0] * x[0] + x[1] * x[1] - 4, x[0] * x[1] - 1] }
        let gj: ([Float]) throws -> [Float] = { x in [2 * x[0], 2 * x[1], x[1], x[0]] }
        let r32 = try solveSystem(g, s32)
        let j32 = try solveSystemWithJacobian(g, gj, s32)
        XCTAssertTrue(close(r32.x, c64, 1e-3))
        XCTAssertTrue(close(j32.x, c64, 1e-3))
        let h: ([Double]) throws -> [Double] = { x in [x[0] * x[0] + x[1] * x[1] - 4, x[0] * x[1] - 1] }
        let scaled = SystemOptions<Double>(fTol: o.fTol, xTol: o.xTol, maxEvals: o.maxEvals, scale: [1, 1], step: [1e-7, 1e-7])
        let sc = try solveSystem(h, s0, options: scaled)
        XCTAssertTrue(close(sc.x, c64, 1e-8))
    }

    func testSystemsErrors() throws {
        struct Boom: Error, Equatable {}
        // A start point with a wrong length: the error names the kind.
        for bad in [[Double](), [Double](repeating: 1, count: 51)] {
            XCTAssertThrowsError(try solveSystem(rosenbrockResiduals, bad)) {
                guard case .invalidInput? = $0 as? RootsError else { return XCTFail("kind") }
                XCTAssertEqual(($0 as? RootsError)?.kind, "invalid_input")
            }
        }
        // A result of the wrong length refuses the point.
        XCTAssertThrowsError(try solveSystem({ (_: [Double]) in [0.0] }, [1, 1])) {
            guard case .invalidInput? = $0 as? RootsError else { return XCTFail("kind") }
        }
        // Scale of the wrong length.
        let o = SystemOptions<Double>(fTol: 1e-10, xTol: 1e-10, maxEvals: 100, scale: [1])
        XCTAssertThrowsError(try solveSystem(rosenbrockResiduals, [1, 1], options: o)) {
            guard case .invalidInput? = $0 as? RootsError else { return XCTFail("kind") }
        }
        // An error in the callback stops the solve and reaches the caller; the process goes on.
        var calls = 0
        XCTAssertThrowsError(try solveSystem({ (_: [Double]) -> [Double] in calls += 1; throw Boom() }, [1, 1])) {
            XCTAssertEqual($0 as? Boom, Boom())
        }
        XCTAssertEqual(calls, 1)
        XCTAssertThrowsError(try solveSystemWithJacobian(rosenbrockResiduals, { (_: [Double]) -> [Double] in throw Boom() }, [-1.2, 1])) {
            XCTAssertEqual($0 as? Boom, Boom())
        }
        XCTAssertThrowsError(try solveSystem({ (_: [Float]) -> [Float] in throw Boom() }, [1, 1] as [Float])) {
            XCTAssertEqual($0 as? Boom, Boom())
        }
        let again = try solveSystem(rosenbrockResiduals, try column("rosenbrock", 2))
        let want = try column("rosenbrock", 4)
        XCTAssertTrue(close(again.x, want, 1e-9))
    }

    func testFourThreads() async throws {
        let sums = await withTaskGroup(of: (Int, Double).self) { group in
            for i in 0..<4 {
                group.addTask {
                    var sum = 0.0
                    for _ in 0..<500 {
                        sum += (try? brent({ (x: Double) in x * x - Double(i + 2) }, 0, 4).root) ?? .nan
                    }
                    return (i, sum / 500)
                }
            }
            var out: [(Int, Double)] = []
            for await r in group { out.append(r) }
            return out
        }
        for (i, mean) in sums { XCTAssertEqual(mean, Double(i + 2).squareRoot(), accuracy: 1e-9) }
    }
}
