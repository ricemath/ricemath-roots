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
            swiftSettings: [.unsafeFlags(["-warnings-as-errors"])]
        ),
        .executableTarget(
            name: "RiceMathRootsExample",
            dependencies: ["RiceMathRoots"],
            swiftSettings: [.unsafeFlags(["-warnings-as-errors"])]
        ),
        .testTarget(
            name: "RiceMathRootsTests",
            dependencies: ["RiceMathRoots"],
            swiftSettings: [.unsafeFlags(["-warnings-as-errors"])]
        ),
    ],
    swiftLanguageModes: [.v6]
)
