// Materialize short local names for the original XCTest attachments and
// verify the physical grid in the screenshot, independently of SwiftUI.
import Foundation
import ImageIO
import CoreGraphics

struct Group: Decodable {
    struct Item: Decodable {
        let exportedFileName: String
        let suggestedHumanReadableName: String
    }
    let attachments: [Item]
}
let folder = URL(fileURLWithPath: CommandLine.arguments[1])
let data = try Data(contentsOf: folder.appendingPathComponent("manifest.json"))
let groups = try JSONDecoder().decode([Group].self, from: data)
var names = Set<String>()
for item in groups.flatMap(\.attachments) {
    let name = String(item.suggestedHumanReadableName.prefix { $0 != "_" })
    guard Int(name.prefix(2)) != nil else { continue }
    try FileManager.default.linkItem(at: folder.appendingPathComponent(item.exportedFileName),
                                     to: folder.appendingPathComponent(name + ".png"))
    names.insert(name)
}
precondition(names.count == 28 && Set(names.map { Int($0.prefix(2))! }) == Set(1...28))
let input = folder.appendingPathComponent("05-land.png")
let source = CGImageSourceCreateWithURL(input as CFURL, nil)!
let image = CGImageSourceCreateImageAtIndex(source, 0, nil)!
let w = image.width, h = image.height, scale = w / 400
precondition(w < h && scale == 3)
let context = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w,
                        space: CGColorSpaceCreateDeviceGray(), bitmapInfo: 0)!
context.draw(image, in: CGRect(x: 0, y: 0, width: w, height: h))
let bytes = context.data!.assumingMemoryBound(to: UInt8.self)
let x = (w - scale * 400) / 2
// No chrome row contains 1200 consecutive monochrome pixels with both tones.
let rows = (0..<h).filter { y in
    let row = UnsafeBufferPointer(start: bytes+y*w+x, count: scale*400)
    return row.allSatisfy { $0 < 2 || $0 > 253 }
}
let y = rows.first!
precondition(rows.count == scale * 240 && rows.last == y + scale * 240 - 1)
for j in 0..<(240 * scale) {
    for i in 0..<(400 * scale) {
        let index = (y+j)*w+x+i
        precondition(bytes[index] == bytes[index - (j%scale)*w - (i%scale)])
    }
}
print("Verified \(w)×\(h), \(scale)× nearest at (\(x), \(y)), \(names.count) captures")
