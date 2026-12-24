// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathRoots",
    products: [
        .library(name: "RiceMathRoots", targets: ["RiceMathRoots"]),
    ],
    targets: [
        // The C library, found through its header in capi/include/.
        .systemLibrary(name: "CRiceMathRoots", path: "Sources/CRiceMathRoots"),
        .target(
            name: "RiceMathRoots",
            dependencies: ["CRiceMathRoots"],
            swiftSettings: [.treatAllWarnings(as: .error)]
        ),
        .executableTarget(
            name: "RiceMathRootsExample",
            dependencies: ["RiceMathRoots"],
            swiftSettings: [.treatAllWarnings(as: .error)]
        ),
        .testTarget(
            name: "RiceMathRootsTests",
            dependencies: ["RiceMathRoots"],
            swiftSettings: [.treatAllWarnings(as: .error)]
        ),
    ],
    swiftLanguageModes: [.v6]
)
