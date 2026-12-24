import Foundation
import RiceMathRoots

let result = try brent({ (x: Double) in x * x - 2 }, 0, 2)
print("root = \(String(format: "%.10f", result.root))")
