import Foundation

enum Faces {
    // Same packed 128-square ink plane as the world. Only resolve a supplied slug hash.
    private static let faces = Bundle.main.url(forResource: "faces", withExtension: "bin", subdirectory: "Art")
        .flatMap { try? Data(contentsOf: $0, options: .mappedIfSafe) }

    static func ink(_ hash: UInt32) -> Data? {
        guard let faces, faces.count >= 8, faces.starts(with: "FACE".utf8) else { return nil }
        func word(_ offset: Int) -> UInt32 {
            faces.withUnsafeBytes { $0.loadUnaligned(fromByteOffset: offset, as: UInt32.self) }
        }
        let count = Int(word(4))
        guard faces.count == 8 + count * (4 + 5120),
              let index = (0..<count).first(where: { word(8 + 4 * $0) == hash }) else { return nil }
        let offset = 8 + count * 4 + index * 5120
        return faces.subdata(in: offset..<(offset + 2048))
    }
}
