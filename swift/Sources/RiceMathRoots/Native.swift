import CRiceMathRoots

/// The error detail of the C library, in Double fields for both precisions.
public struct RootsErrorData: Sendable {
    var status: Int32 = 0
    var x = Double.nan
    var value = Double.nan
    var lo = Double.nan
    var hi = Double.nan
    var fLo = Double.nan
    var fHi = Double.nan
    var reason = ""
}

/// The call back that holds your closure, the error that it threw and nothing else.
/// A Swift error never crosses C: the trampoline stores it and returns NaN, which stops the solve.
final class CallbackBox<T: RootsFloat> {
    let eval: (T) throws -> (T, T, T)
    var error: (any Error)?

    init(_ eval: @escaping (T) throws -> (T, T, T)) {
        self.eval = eval
    }

    func call(_ x: T) -> (T, T, T) {
        if error != nil { return (.nan, .nan, .nan) }
        do {
            return try eval(x)
        } catch {
            self.error = error
            return (.nan, .nan, .nan)
        }
    }
}

func box<T: RootsFloat>(_ ctx: UnsafeMutableRawPointer?) -> CallbackBox<T> {
    Unmanaged<CallbackBox<T>>.fromOpaque(ctx!).takeUnretainedValue()
}

func text(_ bytes: UnsafeRawBufferPointer) -> String {
    String(decoding: bytes.prefix { $0 != 0 }, as: UTF8.self)
}

/// A floating-point type that the C library supports: `Double` and `Float`.
/// The underscored members are for the library itself.
public protocol RootsFloat: BinaryFloatingPoint, Sendable {
    static func _bracketSolve(_ m: RootsMethod, _ ctx: UnsafeMutableRawPointer, _ a: Self, _ b: Self,
                              _ o: RootsOptions<Self>) -> (RootsResult<Self>, RootsErrorData)
    static func _derivativeSolve(_ m: RootsMethod, _ ctx: UnsafeMutableRawPointer, _ a: Self, _ b: Self,
                                 _ x0: Self, _ o: RootsOptions<Self>) -> (RootsResult<Self>, RootsErrorData)
    static func _expand(_ ctx: UnsafeMutableRawPointer, _ a: Self, _ b: Self, _ factor: Self,
                        _ maxSteps: UInt32) -> (RootsBracket<Self>, RootsErrorData)
    static func _defaultOptions() -> RootsOptions<Self>
    static func _systemDefaults() -> SystemOptions<Self>
    static func _systemSolve(_ ctx: UnsafeMutableRawPointer, _ jacobian: Bool, _ x0: [Self],
                             _ o: SystemOptions<Self>, _ workLen: Int) -> (SystemRoot<Self>, RootsErrorData)
}

/// The box of a system callback: your closures, the error that one threw and the size.
/// A Swift error never crosses C: it is stored, the callback refuses the point and the solve stops.
final class SystemBox<T: RootsFloat> {
    let n: Int
    let f: ([T]) throws -> [T]
    let jac: (([T]) throws -> [T])?
    var error: (any Error)?

    init(n: Int, f: @escaping ([T]) throws -> [T], jac: (([T]) throws -> [T])?) {
        self.n = n
        self.f = f
        self.jac = jac
    }

    /// Returns 1 when `out` is written, 0 to refuse the point (also for a result of the wrong length).
    func call(_ x: UnsafePointer<T>?, _ out: UnsafeMutablePointer<T>?, jacobian: Bool) -> Int32 {
        guard error == nil, let x, let out, let fn = jacobian ? jac : f else { return 0 }
        let want = jacobian ? n * n : n
        do {
            let r = try fn(Array(UnsafeBufferPointer(start: x, count: n)))
            guard r.count == want else { return 0 }
            for i in 0..<want { out[i] = r[i] }
            return 1
        } catch {
            self.error = error
            return 0
        }
    }
}

func sysBox<T: RootsFloat>(_ ctx: UnsafeMutableRawPointer?) -> SystemBox<T> {
    Unmanaged<SystemBox<T>>.fromOpaque(ctx!).takeUnretainedValue()
}

/// Calls `body` with a pointer to the values of an optional array (nil for nil).
func withOptionalPointer<T, R>(_ a: [T]?, _ body: (UnsafePointer<T>?) -> R) -> R {
    guard let a else { return body(nil) }
    return a.withUnsafeBufferPointer { body($0.baseAddress) }
}

extension Double: RootsFloat {
    static let fn0: rm_roots_fn = { x, ctx in box(ctx).call(x).0 }
    static let fn1: rm_roots_fn_d1 = { x, ctx, v, d1 in
        let r: (Double, Double, Double) = box(ctx).call(x)
        v?.pointee = r.0
        d1?.pointee = r.1
    }
    static let fn2: rm_roots_fn_d2 = { x, ctx, v, d1, d2 in
        let r: (Double, Double, Double) = box(ctx).call(x)
        v?.pointee = r.0
        d1?.pointee = r.1
        d2?.pointee = r.2
    }

    static func data(_ e: inout rm_roots_error) -> RootsErrorData {
        let reason = withUnsafeBytes(of: &e.reason) { text($0) }
        return RootsErrorData(status: e.status, x: e.x, value: e.value, lo: e.lo, hi: e.hi,
                              fLo: e.f_lo, fHi: e.f_hi, reason: reason)
    }

    public static func _bracketSolve(_ m: RootsMethod, _ ctx: UnsafeMutableRawPointer, _ a: Double, _ b: Double,
                                     _ o: RootsOptions<Double>) -> (RootsResult<Double>, RootsErrorData) {
        let solve = switch m {
        case .bisect: rm_roots_bisect_detail
        case .brent: rm_roots_brent_detail
        case .toms748: rm_roots_toms748_detail
        case .chandrupatla: rm_roots_chandrupatla_detail
        case .itp: rm_roots_itp_detail
        default: rm_roots_ridders_detail
        }
        var opts = rm_roots_options(xtol: o.xtol, rtol: o.rtol, max_iter: o.maxIter)
        var out = rm_roots_result()
        var err = rm_roots_error()
        let status = solve(fn0, ctx, a, b, &opts, &out, &err)
        var d = data(&err)
        d.status = status
        let r = RootsResult<Double>(root: out.root, value: out.value, lo: out.lo, hi: out.hi,
                                    iterations: out.iterations, evaluations: out.evaluations,
                                    stop: StopReason(rawValue: out.stop) ?? .none)
        return (r, d)
    }

    public static func _derivativeSolve(_ m: RootsMethod, _ ctx: UnsafeMutableRawPointer, _ a: Double, _ b: Double,
                                        _ x0: Double, _ o: RootsOptions<Double>) -> (RootsResult<Double>, RootsErrorData) {
        var opts = rm_roots_options(xtol: o.xtol, rtol: o.rtol, max_iter: o.maxIter)
        var out = rm_roots_result()
        var err = rm_roots_error()
        let status = m == .newton
            ? rm_roots_newton_detail(fn1, ctx, a, b, x0, &opts, &out, &err)
            : rm_roots_halley_detail(fn2, ctx, a, b, x0, &opts, &out, &err)
        var d = data(&err)
        d.status = status
        let r = RootsResult<Double>(root: out.root, value: out.value, lo: out.lo, hi: out.hi,
                                    iterations: out.iterations, evaluations: out.evaluations,
                                    stop: StopReason(rawValue: out.stop) ?? .none)
        return (r, d)
    }

    public static func _expand(_ ctx: UnsafeMutableRawPointer, _ a: Double, _ b: Double, _ factor: Double,
                               _ maxSteps: UInt32) -> (RootsBracket<Double>, RootsErrorData) {
        var out = rm_roots_bracket()
        var err = rm_roots_error()
        let status = rm_roots_expand_bracket_detail(fn0, ctx, a, b, factor, maxSteps, &out, &err)
        var d = data(&err)
        d.status = status
        return (RootsBracket(lo: out.lo, hi: out.hi, fLo: out.f_lo, fHi: out.f_hi, evaluations: out.evaluations), d)
    }

    public static func _defaultOptions() -> RootsOptions<Double> {
        var o = rm_roots_options()
        _ = rm_roots_options_default(&o)
        return RootsOptions(xtol: o.xtol, rtol: o.rtol, maxIter: o.max_iter)
    }

    static let sysF: rm_roots_system_fn = { x, out, ctx in
        let b: SystemBox<Double> = sysBox(ctx)
        return b.call(x, out, jacobian: false)
    }
    static let sysJ: rm_roots_system_fn = { x, out, ctx in
        let b: SystemBox<Double> = sysBox(ctx)
        return b.call(x, out, jacobian: true)
    }

    public static func _systemDefaults() -> SystemOptions<Double> {
        var o = rm_roots_system_options()
        _ = rm_roots_system_options_default(&o)
        return SystemOptions(fTol: o.f_tol, xTol: o.x_tol, maxEvals: o.max_evals)
    }

    public static func _systemSolve(_ ctx: UnsafeMutableRawPointer, _ jacobian: Bool, _ x0: [Double],
                                    _ o: SystemOptions<Double>, _ workLen: Int) -> (SystemRoot<Double>, RootsErrorData) {
        let n = x0.count
        // One element at least, so that a wrong n reaches the C library as a non-null buffer.
        var x = x0.isEmpty ? [0] : x0
        var fx = [Double](repeating: 0, count: max(1, n))
        var work = [Double](repeating: 0, count: max(1, workLen))
        var out = rm_roots_system_result()
        var err = rm_roots_error()
        let status: Int32 = withOptionalPointer(o.scale) { sc in
            withOptionalPointer(o.step) { st in
                var opts = rm_roots_system_options(f_tol: o.fTol, x_tol: o.xTol, max_evals: o.maxEvals, scale: sc, step: st)
                return x.withUnsafeMutableBufferPointer { xp in
                    fx.withUnsafeMutableBufferPointer { fp in
                        work.withUnsafeMutableBufferPointer { wp in
                            jacobian
                                ? rm_roots_solve_system_with_jacobian(sysF, sysJ, ctx, UInt32(n), xp.baseAddress, fp.baseAddress,
                                                                      &opts, wp.baseAddress, UInt32(workLen), &out, &err)
                                : rm_roots_solve_system(sysF, ctx, UInt32(n), xp.baseAddress, fp.baseAddress,
                                                        &opts, wp.baseAddress, UInt32(workLen), &out, &err)
                        }
                    }
                }
            }
        }
        var d = data(&err)
        d.status = status
        let r = SystemRoot<Double>(x: Array(x.prefix(n)), f: Array(fx.prefix(n)),
                                   stop: SystemStop(rawValue: out.stop) ?? .noProgress,
                                   residual: out.residual, condition: out.condition, iterations: out.iterations,
                                   evaluations: out.evaluations, jacobianEvaluations: out.jacobian_evaluations)
        return (r, d)
    }
}

extension Float: RootsFloat {
    static let fn0: rm_roots_fn_f32 = { x, ctx in box(ctx).call(x).0 }
    static let fn1: rm_roots_fn_d1_f32 = { x, ctx, v, d1 in
        let r: (Float, Float, Float) = box(ctx).call(x)
        v?.pointee = r.0
        d1?.pointee = r.1
    }
    static let fn2: rm_roots_fn_d2_f32 = { x, ctx, v, d1, d2 in
        let r: (Float, Float, Float) = box(ctx).call(x)
        v?.pointee = r.0
        d1?.pointee = r.1
        d2?.pointee = r.2
    }

    static func data(_ e: inout rm_roots_error_f32) -> RootsErrorData {
        let reason = withUnsafeBytes(of: &e.reason) { text($0) }
        return RootsErrorData(status: e.status, x: Double(e.x), value: Double(e.value), lo: Double(e.lo),
                              hi: Double(e.hi), fLo: Double(e.f_lo), fHi: Double(e.f_hi), reason: reason)
    }

    public static func _bracketSolve(_ m: RootsMethod, _ ctx: UnsafeMutableRawPointer, _ a: Float, _ b: Float,
                                     _ o: RootsOptions<Float>) -> (RootsResult<Float>, RootsErrorData) {
        let solve = switch m {
        case .bisect: rm_roots_bisect_detail_f32
        case .brent: rm_roots_brent_detail_f32
        case .toms748: rm_roots_toms748_detail_f32
        case .chandrupatla: rm_roots_chandrupatla_detail_f32
        case .itp: rm_roots_itp_detail_f32
        default: rm_roots_ridders_detail_f32
        }
        var opts = rm_roots_options_f32(xtol: o.xtol, rtol: o.rtol, max_iter: o.maxIter)
        var out = rm_roots_result_f32()
        var err = rm_roots_error_f32()
        let status = solve(fn0, ctx, a, b, &opts, &out, &err)
        var d = data(&err)
        d.status = status
        let r = RootsResult<Float>(root: out.root, value: out.value, lo: out.lo, hi: out.hi,
                                   iterations: out.iterations, evaluations: out.evaluations,
                                   stop: StopReason(rawValue: out.stop) ?? .none)
        return (r, d)
    }

    public static func _derivativeSolve(_ m: RootsMethod, _ ctx: UnsafeMutableRawPointer, _ a: Float, _ b: Float,
                                        _ x0: Float, _ o: RootsOptions<Float>) -> (RootsResult<Float>, RootsErrorData) {
        var opts = rm_roots_options_f32(xtol: o.xtol, rtol: o.rtol, max_iter: o.maxIter)
        var out = rm_roots_result_f32()
        var err = rm_roots_error_f32()
        let status = m == .newton
            ? rm_roots_newton_detail_f32(fn1, ctx, a, b, x0, &opts, &out, &err)
            : rm_roots_halley_detail_f32(fn2, ctx, a, b, x0, &opts, &out, &err)
        var d = data(&err)
        d.status = status
        let r = RootsResult<Float>(root: out.root, value: out.value, lo: out.lo, hi: out.hi,
                                   iterations: out.iterations, evaluations: out.evaluations,
                                   stop: StopReason(rawValue: out.stop) ?? .none)
        return (r, d)
    }

    public static func _expand(_ ctx: UnsafeMutableRawPointer, _ a: Float, _ b: Float, _ factor: Float,
                               _ maxSteps: UInt32) -> (RootsBracket<Float>, RootsErrorData) {
        var out = rm_roots_bracket_f32()
        var err = rm_roots_error_f32()
        let status = rm_roots_expand_bracket_detail_f32(fn0, ctx, a, b, factor, maxSteps, &out, &err)
        var d = data(&err)
        d.status = status
        return (RootsBracket(lo: out.lo, hi: out.hi, fLo: out.f_lo, fHi: out.f_hi, evaluations: out.evaluations), d)
    }

    public static func _defaultOptions() -> RootsOptions<Float> {
        var o = rm_roots_options_f32()
        _ = rm_roots_options_default_f32(&o)
        return RootsOptions(xtol: o.xtol, rtol: o.rtol, maxIter: o.max_iter)
    }

    static let sysF: rm_roots_system_fn_f32 = { x, out, ctx in
        let b: SystemBox<Float> = sysBox(ctx)
        return b.call(x, out, jacobian: false)
    }
    static let sysJ: rm_roots_system_fn_f32 = { x, out, ctx in
        let b: SystemBox<Float> = sysBox(ctx)
        return b.call(x, out, jacobian: true)
    }

    public static func _systemDefaults() -> SystemOptions<Float> {
        var o = rm_roots_system_options_f32()
        _ = rm_roots_system_options_default_f32(&o)
        return SystemOptions(fTol: o.f_tol, xTol: o.x_tol, maxEvals: o.max_evals)
    }

    public static func _systemSolve(_ ctx: UnsafeMutableRawPointer, _ jacobian: Bool, _ x0: [Float],
                                    _ o: SystemOptions<Float>, _ workLen: Int) -> (SystemRoot<Float>, RootsErrorData) {
        let n = x0.count
        var x = x0.isEmpty ? [0] : x0
        var fx = [Float](repeating: 0, count: max(1, n))
        var work = [Float](repeating: 0, count: max(1, workLen))
        var out = rm_roots_system_result_f32()
        var err = rm_roots_error_f32()
        let status: Int32 = withOptionalPointer(o.scale) { sc in
            withOptionalPointer(o.step) { st in
                var opts = rm_roots_system_options_f32(f_tol: o.fTol, x_tol: o.xTol, max_evals: o.maxEvals, scale: sc, step: st)
                return x.withUnsafeMutableBufferPointer { xp in
                    fx.withUnsafeMutableBufferPointer { fp in
                        work.withUnsafeMutableBufferPointer { wp in
                            jacobian
                                ? rm_roots_solve_system_with_jacobian_f32(sysF, sysJ, ctx, UInt32(n), xp.baseAddress, fp.baseAddress,
                                                                          &opts, wp.baseAddress, UInt32(workLen), &out, &err)
                                : rm_roots_solve_system_f32(sysF, ctx, UInt32(n), xp.baseAddress, fp.baseAddress,
                                                            &opts, wp.baseAddress, UInt32(workLen), &out, &err)
                        }
                    }
                }
            }
        }
        var d = data(&err)
        d.status = status
        let r = SystemRoot<Float>(x: Array(x.prefix(n)), f: Array(fx.prefix(n)),
                                  stop: SystemStop(rawValue: out.stop) ?? .noProgress,
                                  residual: out.residual, condition: out.condition, iterations: out.iterations,
                                  evaluations: out.evaluations, jacobianEvaluations: out.jacobian_evaluations)
        return (r, d)
    }
}
