// Verify the invocation drew the intended plate, independently of the URL handler.
import Foundation
import ImageIO
import CoreGraphics

let home = URL(fileURLWithPath: CommandLine.arguments[1])
let art = URL(fileURLWithPath: CommandLine.arguments[2])
let faces = try Data(contentsOf: art.appending(path: "faces.bin"))
func word(_ at: Int) -> UInt32 {
    faces.withUnsafeBytes { $0.loadUnaligned(fromByteOffset: at, as: UInt32.self) }
}
let count = Int(word(4))
let index = (0..<count).first { word(8 + $0 * 4) == 4243960464 }! // mola-strata
let offset = 8 + count * 4 + index * 5120
for id in [1, 65] {
    let input = home.appending(path: "card-\(id).png")
    let source = CGImageSourceCreateWithURL(input as CFURL, nil)!
    let image = CGImageSourceCreateImageAtIndex(source, 0, nil)!
    let w = image.width, h = image.height
    precondition(w < h)
    let context = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w,
                            space: CGColorSpaceCreateDeviceGray(), bitmapInfo: 0)!
    context.draw(image, in: CGRect(x: 0, y: 0, width: w, height: h))
    let pixels = context.data!.assumingMemoryBound(to: UInt8.self)
    // At 3x, the plate is 900 px square with 48 px margins. Find the
    // longest white border run so text above and below cannot move its center.
    var length = 0, longest = 0, center = 0
    for y in 0..<h {
        let white = pixels[y*w + w/2 - 420] > 240 && pixels[y*w + w/2 + 420] > 240
        length = white ? length + 1 : 0
        if length > longest {
            longest = length
            center = y + 1 - length / 2
        }
    }
    if id == 65 {
        precondition(longest < 50)
        print("Unknown card withheld")
        continue
    }
    precondition(longest > 800)
    var mismatches = 0
    for y in 0..<128 {
        for x in 0..<128 {
            let px = w/2 - 402 + (2*x+1)*804/256
            let py = center - 402 + (2*y+1)*804/256
            let expected = faces[offset + y*16 + x/8] & (128 >> (x%8)) != 0
            if (pixels[py*w+px] > 127) != expected { mismatches += 1 }
        }
    }
    print("Mola Strata · \(mismatches) differing samples of 16384")
    precondition(mismatches == 0)
}
