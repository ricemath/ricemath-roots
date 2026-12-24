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
        return RootsOptions(xtol: o.xtol, rtol: o.rtol, max_iter: o.max_iter)
    }
}
