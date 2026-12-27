import Foundation
import CoreGraphics

extension Data {
    var portrait: CGImage? {
        guard count == 2048 else { return nil }
        return CGImage(width: 128, height: 128, bitsPerComponent: 1, bitsPerPixel: 1,
                       bytesPerRow: 16, space: CGColorSpaceCreateDeviceGray(), bitmapInfo: [],
                       provider: CGDataProvider(data: self as CFData)!, decode: nil,
                       shouldInterpolate: false, intent: .defaultIntent)
    }
}
