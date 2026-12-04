// UIKit scene adoption for winit 0.30.
// Adapted from bevy_ios_toolkit (MIT License):
// https://github.com/marmikshah/bevy_ios_toolkit
// This bridge only attaches winit's orphaned UIWindow to the active scene.
import Foundation

#if canImport(UIKit)
import UIKit
import ObjectiveC

@MainActor private enum RustudioSceneConnection {
    static weak var scene: UIWindowScene?
    static let pending = NSHashTable<UIWindow>.weakObjects()
    static var installed = false

    static func install() {
        guard !installed else { return }
        guard let original = class_getInstanceMethod(UIWindow.self, #selector(UIWindow.makeKeyAndVisible)),
              let replacement = class_getInstanceMethod(UIWindow.self, #selector(UIWindow.rustudio_makeKeyAndVisible))
        else { preconditionFailure("UIWindow.makeKeyAndVisible is unavailable") }
        method_exchangeImplementations(original, replacement)
        installed = true
    }
}

extension UIWindow {
    @objc fileprivate dynamic func rustudio_makeKeyAndVisible() {
        let connected = windowScene.map { UIApplication.shared.connectedScenes.contains($0) } ?? false
        if !connected,
           let winitClass = NSClassFromString("WinitUIWindow"), isKind(of: winitClass) {
            if let scene = RustudioSceneConnection.scene {
                windowScene = scene
                frame = scene.coordinateSpace.bounds
            } else {
                RustudioSceneConnection.pending.add(self)
            }
        }
        // After method exchange this invokes UIKit's original implementation.
        rustudio_makeKeyAndVisible()
    }
}

/// Must match UISceneDelegateClassName in Info.plist.
@objc(BevyIosToolkitSceneDelegate)
public final class RustudioSceneDelegate: NSObject, UIWindowSceneDelegate {
    public func scene(_ scene: UIScene, willConnectTo session: UISceneSession,
                      options connectionOptions: UIScene.ConnectionOptions) {
        guard let scene = scene as? UIWindowScene,
              session.role == .windowApplication else { return }
        RustudioSceneConnection.scene = scene
        RustudioSceneConnection.install()
        let pending = RustudioSceneConnection.pending.allObjects
        RustudioSceneConnection.pending.removeAllObjects()
        for window in pending {
            window.makeKeyAndVisible()
        }
    }

    public func sceneDidDisconnect(_ scene: UIScene) {
        if RustudioSceneConnection.scene === scene { RustudioSceneConnection.scene = nil }
    }
}

@_cdecl("platform_register_scene_delegate")
public func platform_register_scene_delegate() {
    // Force ObjC runtime registration before UIApplicationMain reads Info.plist.
    _ = NSStringFromClass(RustudioSceneDelegate.self)
    MainActor.assumeIsolated { RustudioSceneConnection.install() }
}
#else
@_cdecl("platform_register_scene_delegate")
public func platform_register_scene_delegate() {}
#endif
