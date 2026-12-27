import SwiftUI

struct Sighting: Identifiable {
    let id: UInt32
    let name, temperament, distinctive, note, status: String
    let layer: String
    let ink: Data?
    var portrait: CGImage? { ink?.portrait }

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
        ink = Faces.ink(card.portrait)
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
    let accompany: (UInt32) -> Void
    @State private var companion = World.read()?.companion.id
    @Environment(\.dismiss) private var dismiss
    @Environment(\.dynamicTypeSize) private var type
    @State private var search = ""
    @State var path: [UInt32]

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
                        Section {
                            Button {
                                accompany(entry.id)
                                companion = World.read()?.companion.id
                            } label: {
                                Label(companion == entry.id ? "Your companion" : "Travel together",
                                      systemImage: companion == entry.id ? "checkmark.circle" : "circle")
                            }
                            .disabled(companion == entry.id)
                            ShareLink(item: Invitation.url(entry.id)) {
                                Label("Share creature card", systemImage: "square.and.arrow.up")
                            }
                        }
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
