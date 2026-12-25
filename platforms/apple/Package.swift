// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "Mauiurl_launcher",
    platforms: [.iOS(.v15), .macOS(.v12), .tvOS(.v15), .watchOS("26.0")],
    products: [.library(name: "Mauiurl_launcher", type: .static, targets: ["Mauiurl_launcher"])],
    targets: [.target(name: "Mauiurl_launcher", path: "Sources")]
)
