// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "KVMApp",
    platforms: [.macOS(.v14)],
    targets: [
        .target(name: "KVMKit"),
        .executableTarget(name: "KVMApp", dependencies: ["KVMKit"]),
        // Draws each screen to an image, to review the design without running the app.
        .executableTarget(name: "Snapshots", dependencies: ["KVMKit"]),
        .testTarget(name: "KVMKitTests", dependencies: ["KVMKit"]),
    ]
)
