// UIKit clipboard bridge for the Rust editor.
// The Rust editor event loop runs on the main thread, so UIPasteboard access
// remains on UIKit's required thread.
import Foundation
import UIKit

@_cdecl("rustudio_ios_clipboard_get")
public func rustudio_ios_clipboard_get(
    _ buffer: UnsafeMutablePointer<CChar>?,
    _ capacity: Int
) -> Int {
    MainActor.assumeIsolated {
        guard let text = UIPasteboard.general.string else { return 0 }
        let bytes = Array(text.utf8)
        guard let buffer, capacity > 0 else { return bytes.count }
        let count = min(bytes.count, capacity - 1)
        for i in 0..<count { buffer[i] = CChar(bitPattern: bytes[i]) }
        buffer[count] = 0
        return bytes.count
    }
}

@_cdecl("rustudio_ios_clipboard_set")
public func rustudio_ios_clipboard_set(_ value: UnsafePointer<CChar>?) {
    MainActor.assumeIsolated {
        guard let value else { return }
        UIPasteboard.general.string = String(cString: value)
    }
}
