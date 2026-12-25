import CRiceMathRoots

/// The default options of the C library for `Double` or `Float`.
public func defaultOptions<T: RootsFloat>(for type: T.Type = T.self) -> RootsOptions<T> {
    T._defaultOptions()
}

func fail(_ d: RootsErrorData) -> RootsError {
    switch d.status {
    case 1: .noSignChange(lo: d.lo, hi: d.hi, fLo: d.fLo, fHi: d.fHi)
    case 2: .nonFiniteValue(x: d.x, value: d.value)
    case 3: .invalidInput(reason: d.reason)
    case 4: .iterationLimit(best: d.x, lo: d.lo, hi: d.hi)
    case 5: .nullPointer
    case 6: .panic
    default: .unknown(status: d.status)
    }
}

/// Run one call with a callback box; a Swift error of the callback is thrown again after the C call.
func run<T: RootsFloat, R>(_ eval: @escaping (T) throws -> (T, T, T),
                           _ call: (UnsafeMutableRawPointer) -> (R, RootsErrorData)) throws -> R {
    let holder = CallbackBox<T>(eval)
    let (result, data) = withExtendedLifetime(holder) {
        call(Unmanaged.passUnretained(holder).toOpaque())
    }
    if let error = holder.error { throw error }
    if data.status != 0 { throw fail(data) }
    return result
}

func bracketed<T: RootsFloat>(_ m: RootsMethod, _ f: (T) throws -> T, _ a: T, _ b: T,
                              _ options: RootsOptions<T>?) throws -> RootsResult<T> {
    let o = options ?? T._defaultOptions()
    return try withoutActuallyEscaping(f) { g in
        try run({ (try g($0), 0, 0) }) { T._bracketSolve(m, $0, a, b, o) }
    }
}

/// Bisection: cuts the interval in half again and again.
public func bisect<T: RootsFloat>(_ f: (T) throws -> T, _ a: T, _ b: T,
                                  options: RootsOptions<T>? = nil) throws -> RootsResult<T> {
    try bracketed(.bisect, f, a, b, options)
}

/// Brent's method: quick and safe on a bracket, no derivative.
public func brent<T: RootsFloat>(_ f: (T) throws -> T, _ a: T, _ b: T,
                                 options: RootsOptions<T>? = nil) throws -> RootsResult<T> {
    try bracketed(.brent, f, a, b, options)
}

/// TOMS 748: few calls of your function.
public func toms748<T: RootsFloat>(_ f: (T) throws -> T, _ a: T, _ b: T,
                                   options: RootsOptions<T>? = nil) throws -> RootsResult<T> {
    try bracketed(.toms748, f, a, b, options)
}

/// Chandrupatla's method: quick on smooth functions, safe on hard ones.
public func chandrupatla<T: RootsFloat>(_ f: (T) throws -> T, _ a: T, _ b: T,
                                        options: RootsOptions<T>? = nil) throws -> RootsResult<T> {
    try bracketed(.chandrupatla, f, a, b, options)
}

/// ITP: a firm limit on the number of steps.
public func itp<T: RootsFloat>(_ f: (T) throws -> T, _ a: T, _ b: T,
                               options: RootsOptions<T>? = nil) throws -> RootsResult<T> {
    try bracketed(.itp, f, a, b, options)
}

/// Ridders' method: a smooth, steady search.
public func ridders<T: RootsFloat>(_ f: (T) throws -> T, _ a: T, _ b: T,
                                   options: RootsOptions<T>? = nil) throws -> RootsResult<T> {
    try bracketed(.ridders, f, a, b, options)
}

/// Safeguarded Newton. `f` returns the value and the first derivative.
public func newton<T: RootsFloat>(_ f: (T) throws -> (T, T), _ a: T, _ b: T, _ x0: T,
                                  options: RootsOptions<T>? = nil) throws -> RootsResult<T> {
    let o = options ?? T._defaultOptions()
    return try withoutActuallyEscaping(f) { g in
        try run({ let r = try g($0); return (r.0, r.1, 0) }) { T._derivativeSolve(.newton, $0, a, b, x0, o) }
    }
}

/// Safeguarded Halley. `f` returns the value, the first and the second derivative.
public func halley<T: RootsFloat>(_ f: (T) throws -> (T, T, T), _ a: T, _ b: T, _ x0: T,
                                  options: RootsOptions<T>? = nil) throws -> RootsResult<T> {
    let o = options ?? T._defaultOptions()
    return try withoutActuallyEscaping(f) { g in
        try run({ try g($0) }) { T._derivativeSolve(.halley, $0, a, b, x0, o) }
    }
}

/// The most unknowns of a system.
public let maxUnknowns = 50

/// The length of the work array for `n` unknowns: 2 n^2 + 11 n, or 0 for `n` outside 1 to 50.
public func systemWorkLen(_ n: Int) -> UInt32 {
    n < 0 || n > Int(UInt32.max) ? 0 : rm_roots_system_work_len(UInt32(n))
}

/// The default options of the C library for systems, for `Double` or `Float`. No scale and no step.
public func systemOptionsDefault<T: RootsFloat>(for type: T.Type = T.self) -> SystemOptions<T> {
    T._systemDefaults()
}

func systemSolve<T: RootsFloat>(_ f: ([T]) throws -> [T], _ jac: (([T]) throws -> [T])?, _ x0: [T],
                                _ options: SystemOptions<T>?) throws -> SystemRoot<T> {
    let o = options ?? T._systemDefaults()
    let n = x0.count
    if let s = o.scale, s.count != n { throw RootsError.invalidInput(reason: "scale must hold n values") }
    if let s = o.step, s.count != n { throw RootsError.invalidInput(reason: "step must hold n values") }
    // The binding makes the work array, with the length that the C function gives.
    let workLen = Int(systemWorkLen(n))
    return try withoutActuallyEscaping(f) { g in
        func go(_ h: (([T]) throws -> [T])?) throws -> SystemRoot<T> {
            let holder = SystemBox<T>(n: n, f: g, jac: h)
            let (result, data) = withExtendedLifetime(holder) {
                T._systemSolve(Unmanaged.passUnretained(holder).toOpaque(), h != nil, x0, o, workLen)
            }
            if let error = holder.error { throw error }
            if data.status != 0 { throw fail(data) }
            return result
        }
        if let jac {
            return try withoutActuallyEscaping(jac) { j in try go(j) }
        }
        return try go(nil)
    }
}

/// Solves F(x) = 0 for n equations in n unknowns, with a difference Jacobian.
/// `f` takes the n unknowns and returns the n residuals; if it throws, the solve stops and the same
/// error reaches the caller. A result of the wrong length refuses the point (kind `invalid_input`).
/// `x0` is the start point (1 to 50 values; any other length is `invalid_input`).
public func solveSystem<T: RootsFloat>(_ f: ([T]) throws -> [T], _ x0: [T],
                                       options: SystemOptions<T>? = nil) throws -> SystemRoot<T> {
    try systemSolve(f, nil, x0, options)
}

/// Solves F(x) = 0 with the Jacobian of the caller. `jac` returns the row-major n by n matrix,
/// element `i * n + j` is the derivative of equation i by unknown j.
public func solveSystemWithJacobian<T: RootsFloat>(_ f: ([T]) throws -> [T], _ jac: ([T]) throws -> [T], _ x0: [T],
                                                   options: SystemOptions<T>? = nil) throws -> SystemRoot<T> {
    try withoutActuallyEscaping(jac) { j in try systemSolve(f, j, x0, options) }
}

/// Makes the interval wider around its centre until it has a sign change.
public func expandBracket<T: RootsFloat>(_ f: (T) throws -> T, _ a: T, _ b: T, factor: T = 2,
                                         maxSteps: UInt32 = 60) throws -> RootsBracket<T> {
    try withoutActuallyEscaping(f) { g in
        try run({ (try g($0), 0, 0) }) { T._expand($0, a, b, factor, maxSteps) }
    }
}
