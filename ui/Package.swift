// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "SidehopApp",
    platforms: [.macOS(.v14)],
    targets: [
        .target(name: "SidehopKit"),
        .executableTarget(name: "SidehopApp", dependencies: ["SidehopKit"]),
        // Draws each screen to an image, to review the design without running the app.
        .executableTarget(name: "Snapshots", dependencies: ["SidehopKit"]),
        .testTarget(name: "SidehopKitTests", dependencies: ["SidehopKit"]),
    ]
)
