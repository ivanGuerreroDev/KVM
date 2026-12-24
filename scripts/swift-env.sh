# Source this before calling swift. It sets SDKROOT and `swift_flags`, and Xcode needs neither.
#
# The Command Line Tools lack two plugins that Xcode has: SwiftUI's macros, which only the SDKs from macOS 27 on
# use, and the path to Swift Testing's.

swift_flags=()
developer="$(xcode-select -p)"
if [[ "$developer" == */CommandLineTools ]]; then
    if [[ -z "${SDKROOT:-}" && -d "$developer/SDKs/MacOSX26.sdk" ]]; then
        export SDKROOT="$developer/SDKs/MacOSX26.sdk"
    fi
    if [[ -d "$developer/usr/lib/swift/host/plugins/testing" ]]; then
        swift_flags=(-Xswiftc -plugin-path -Xswiftc "$developer/usr/lib/swift/host/plugins/testing")
    fi
fi
