fn main() {
    maui_plugin::swiftpm::build(
        "Mauiurl_launcher",
        &[
            ("macos", "platforms/apple"),
            ("ios", "platforms/apple"),
            ("tvos", "platforms/apple"),
            ("watchos", "platforms/apple"),
        ],
    );
}
