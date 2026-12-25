import CRiceMathRoots

/// The method that a solver call uses.
public enum RootsMethod: Sendable, Equatable {
    case bisect, brent, toms748, chandrupatla, itp, ridders, newton, halley
}

/// Why a successful search stopped.
public enum StopReason: Int32, Sendable, Equatable {
    case none = 0
    case exactZero = 1
    case tolerance = 2
    case noProgress = 3
}

/// Settings of a solver. The default values come from ``defaultOptions(for:)``.
public struct RootsOptions<T: RootsFloat>: Sendable, Equatable {
    /// Absolute tolerance (unit of x).
    public var xtol: T
    /// Relative tolerance (no unit).
    public var rtol: T
    /// Most iterations.
    public var maxIter: UInt32

    public init(xtol: T, rtol: T, maxIter: UInt32) {
        self.xtol = xtol
        self.rtol = rtol
        self.maxIter = maxIter
    }
}

/// The result of a solver that found a root.
public struct RootsResult<T: RootsFloat>: Sendable, Equatable {
    public var root: T
    public var value: T
    public var lo: T
    public var hi: T
    public var iterations: UInt32
    public var evaluations: UInt32
    public var stop: StopReason
}

/// An interval with a sign change.
public struct RootsBracket<T: RootsFloat>: Sendable, Equatable {
    public var lo: T
    public var hi: T
    public var fLo: T
    public var fHi: T
    public var evaluations: UInt32
}

/// The error of a call. Each case carries the fields of the C error detail that it uses.
public enum RootsError: Error, Sendable, Equatable, CustomStringConvertible {
    case noSignChange(lo: Double, hi: Double, fLo: Double, fHi: Double)
    case nonFiniteValue(x: Double, value: Double)
    case invalidInput(reason: String)
    case iterationLimit(best: Double, lo: Double, hi: Double)
    case nullPointer
    case panic
    case unknown(status: Int32)

    /// The status name of the C library for this kind of error.
    public var kind: String {
        switch self {
        case .noSignChange: statusName(1)
        case .nonFiniteValue: statusName(2)
        case .invalidInput: statusName(3)
        case .iterationLimit: statusName(4)
        case .nullPointer: statusName(5)
        case .panic: statusName(6)
        case .unknown(let status): statusName(status)
        }
    }

    public var description: String {
        switch self {
        case .noSignChange(let lo, let hi, let fLo, let fHi):
            "\(kind): lo=\(lo) hi=\(hi) fLo=\(fLo) fHi=\(fHi)"
        case .nonFiniteValue(let x, let value):
            "\(kind): x=\(x) value=\(value)"
        case .invalidInput(let reason):
            "\(kind): \(reason)"
        case .iterationLimit(let best, let lo, let hi):
            "\(kind): best=\(best) lo=\(lo) hi=\(hi)"
        case .nullPointer, .panic, .unknown:
            kind
        }
    }
}

/// The text name that the C library gives to a status code.
public func statusName(_ status: Int32) -> String {
    String(cString: rm_roots_status_name(status))
}

/// The version text of the C library.
public func version() -> String {
    String(cString: rm_roots_version())
}
