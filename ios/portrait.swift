// Independent physical bounds from the two portrait touch lanes on 27.3.
import Foundation
import ImageIO
import CoreGraphics

let root = URL(fileURLWithPath: CommandLine.arguments[1])
for pose in [27, 33, 39, 45] {
    let png = root.appendingPathComponent("\(pose).png")
    let source = CGImageSourceCreateWithURL(png as CFURL, nil)!
    let image = CGImageSourceCreateImageAtIndex(source, 0, nil)!
    let w = image.width, h = image.height
    let y: Int
    switch (root.deletingLastPathComponent().lastPathComponent, w, h) {
    case ("max", 1320, 2868): y = 570
    case ("small", 1206, 2622): y = 555
    default: fatalError("Unexpected portrait \(w)×\(h)")
    }
    let scale = w / 400, x = (w - 400 * scale) / 2
    let context = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w*4,
                            space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)!
    context.draw(image, in: CGRect(x: 0, y: 0, width: w, height: h))
    let pixels = context.data!.assumingMemoryBound(to: UInt8.self)
    let composed = try Data(contentsOf: root.appendingPathComponent("\(pose).composed"))
    let country = try Data(contentsOf: root.appendingPathComponent("\(pose).bin"))
    precondition(composed.count == 12480 && country.count == 12480)
    // The HUD has a black rule at row 17. No overlays in the middle.
    precondition(composed[17*52 ..< 17*52+50].allSatisfy { $0 == 0 })
    precondition(composed[18*52 ..< 160*52] == country[18*52 ..< 160*52])
    for j in -1...240*scale {
        for i in -x..<(w-x) {
            let at = ((y+j)*w+x+i)*4
            let actual = pixels[at]
            if i < 0 || i >= 400*scale || j < 0 || j >= 240*scale {
                precondition((1..<64).contains(actual) && (1..<64).contains(pixels[at+1]) && (1..<64).contains(pixels[at+2]), "Letterbox at \(i),\(j)")
            } else {
                precondition(actual == pixels[at+1] && actual == pixels[at+2], "Tint at \(i),\(j)")
                let byte = composed[(j/scale)*52 + (i/scale)/8]
                let paper = byte & (128 >> ((i/scale)%8)) != 0
                precondition(actual == (paper ? 255 : 0), "Pose \(pose) at \(i),\(j)")
            }
        }
    }
    print("Pose \(pose) exact at (\(x),\(y)), \(scale)× in \(w)×\(h)")
}
