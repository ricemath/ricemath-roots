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
            dependencies: ["CRiceMathRoots"]
        ),
        .executableTarget(
            name: "RiceMathRootsExample",
            dependencies: ["RiceMathRoots"]
        ),
        .testTarget(
            name: "RiceMathRootsTests",
            dependencies: ["RiceMathRoots"]
        ),
    ],
    swiftLanguageModes: [.v6]
)
