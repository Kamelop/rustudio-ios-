# Rustudio for iOS

This target links the existing Rustudio editor and engine as a static library;
it is not a separate demo editor.

## Generate and build

Requirements: macOS, Xcode 27, Rust, the `aarch64-apple-ios` Rust target,
XcodeGen, and an Apple development signing identity for device installation.
The scene bridge requires iOS 26 or newer; the project is configured for the
iOS 27 SDK and a minimum deployment target of iOS 26.

```sh
rustup target add aarch64-apple-ios
brew install xcodegen
cd ios
xcodegen generate
open Rustudio.xcodeproj
```

Select a physical iPhone or iPad, configure the signing team, then build from
Xcode. The pre-build phase compiles the Rust editor for the arm64 iOS device
target. The app uses winit's UIKit event loop and wgpu's Metal backend. The
Platform Swift package supplies the UIScene delegate needed by current iOS
SDKs; the Rust entry point registers it before starting winit.

The app's Documents directory is exposed in Files. The editor's iOS picker
supports filtered open, multi-file import, folder selection and save paths
inside that directory. Settings, caches and recovery data remain in the
app sandbox. The Xcode pre-build phase stages the device static library into
`ios/rustlib/iphoneos` before linking.

This Xcode target has not yet been compiled or device-tested in this
environment. A signed IPA requires Xcode on macOS and a valid signing
identity/provisioning profile.
