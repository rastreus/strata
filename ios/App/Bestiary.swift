import SwiftUI

struct Sighting: Identifiable {
    let id: UInt32
    let name, temperament, distinctive, note, status: String
    let layer: String
    let portrait: CGImage?

    init(_ card: Discovery) {
        func text<T>(_ field: T) -> String {
            withUnsafeBytes(of: field) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
        }
        id = card.number
        name = text(card.name)
        temperament = text(card.temperament)
        distinctive = text(card.distinctive)
        note = text(card.note)
        status = card.friendFlag == 0 ? "Seen" : "Befriended"
        layer = text(card.layer)
        portrait = Self.face(card.portrait)
    }

    // Same packed 128-square ink plane as the world. Only resolve a supplied slug hash.
    private static let faces = Bundle.main.url(forResource: "faces", withExtension: "bin", subdirectory: "Art")
        .flatMap { try? Data(contentsOf: $0, options: .mappedIfSafe) }

    private static func face(_ hash: UInt32) -> CGImage? {
        guard let faces, faces.count >= 8, faces.starts(with: "FACE".utf8) else { return nil }
        func word(_ offset: Int) -> UInt32 {
            faces.withUnsafeBytes { $0.loadUnaligned(fromByteOffset: offset, as: UInt32.self) }
        }
        let count = Int(word(4))
        guard faces.count == 8 + count * (4 + 5120),
              let index = (0..<count).first(where: { word(8 + 4 * $0) == hash }) else { return nil }
        let offset = 8 + count * 4 + index * 5120
        let ink = faces.subdata(in: offset..<(offset + 2048))
        return CGImage(width: 128, height: 128, bitsPerComponent: 1, bitsPerPixel: 1,
                       bytesPerRow: 16, space: CGColorSpaceCreateDeviceGray(), bitmapInfo: [],
                       provider: CGDataProvider(data: ink as CFData)!, decode: nil,
                       shouldInterpolate: false, intent: .defaultIntent)
    }
}

private struct Plate: View {
    let entry: Sighting
    let size: CGFloat
    var body: some View {
        if let image = entry.portrait {
            Image(decorative: image, scale: 1).resizable().interpolation(.none)
                .frame(width: size, height: size)
                .padding(6).background(.white, in: RoundedRectangle(cornerRadius: 12))
        }
    }
}

struct Bestiary: View {
    let entries: [Sighting]
    let haptics: Bool
    @Environment(\.dismiss) private var dismiss
    @Environment(\.dynamicTypeSize) private var type
    @State private var search = ""
    @State private var path: [UInt32] = []

    private var matches: [Sighting] {
        entries.filter { item in
            search.isEmpty || item.name.localizedStandardContains(search)
                || String(format: "%03u", item.id).contains(search)
        }
    }

    var body: some View {
        NavigationStack(path: $path) {
            Group {
                if entries.isEmpty {
                    ContentUnavailableView("No discoveries yet", systemImage: "book.closed",
                        description: Text("Begin or continue a journey to see the creatures you’ve met."))
                } else {
                    List(matches) { entry in
                        NavigationLink(value: entry.id) {
                            let layout = type.isAccessibilitySize ? AnyLayout(VStackLayout(alignment: .leading))
                                                                 : AnyLayout(HStackLayout(spacing: 16))
                            layout {
                                Plate(entry: entry, size: 64)
                                VStack(alignment: .leading, spacing: 4) {
                                    Text(String(format: "%03u", entry.id)).font(.caption.monospacedDigit())
                                        .foregroundStyle(brass)
                                    Text(entry.name).font(.system(.headline, design: .serif))
                                    Text(entry.status).font(.subheadline).foregroundStyle(.secondary)
                                }
                            }.padding(.vertical, 6)
                        }
                        .accessibilityIdentifier("Sighting-\(entry.id)")
                    }
                    .overlay { if matches.isEmpty { ContentUnavailableView.search(text: search) } }
                    .searchable(text: $search, placement: .navigationBarDrawer(displayMode: .always),
                                prompt: "Name or number")
                }
            }
            .navigationTitle("Bestiary")
            .navigationDestination(for: UInt32.self) { id in
                if let entry = entries.first(where: { $0.id == id }) {
                    List {
                        VStack(spacing: 14) {
                            Plate(entry: entry, size: 256)
                            Text(entry.name).font(.system(.title, design: .serif).italic())
                            Text(entry.status).foregroundStyle(brass)
                        }
                        .frame(maxWidth: .infinity).listRowBackground(Color.clear)
                        Section("Field note") { Text(entry.note) }
                        Section {
                            LabeledContent("Layer", value: entry.layer)
                            LabeledContent("Temperament", value: entry.temperament)
                            LabeledContent("Distinctive", value: entry.distinctive)
                        }
                    }
                    .navigationTitle(String(format: "№ %03u", entry.id))
                    .navigationBarTitleDisplayMode(.inline)
                }
            }
            .toolbar { Button("Done") { dismiss() } }
        }
        .sensoryFeedback(.selection, trigger: path) { _, _ in haptics }
    }
}
