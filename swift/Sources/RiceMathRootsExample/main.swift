import Foundation
import RiceMathRoots

let result = try brent({ (x: Double) in x * x - 2 }, 0, 2)
print("root = \(String(format: "%.10f", result.root))")

// Two equations in two unknowns: x^2 + y^2 = 4 and x y = 1.
let system = try solveSystem({ (v: [Double]) in [v[0] * v[0] + v[1] * v[1] - 4, v[0] * v[1] - 1] }, [2, 0.5])
print("x = \(String(format: "%.6f", system.x[0])), y = \(String(format: "%.6f", system.x[1]))")
