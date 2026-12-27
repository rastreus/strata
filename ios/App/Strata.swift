import SwiftUI
import CoreSpotlight

@main
struct Strata: App {
    var body: some Scene { WindowGroup { Console().preferredColorScheme(.dark) } }
}

let brass = Color(red: 0.92, green: 0.77, blue: 0.51)

struct Console: View {
    @StateObject private var session = Session()
    @Environment(\.scenePhase) private var phase
    @Environment(\.displayScale) private var scale
    @Environment(\.accessibilityReduceMotion) private var reduced
    @AppStorage("still") private var still = false
    @AppStorage("sound") private var sound = true
    @State private var playing = false
    @AppStorage("haptics") private var haptics = true
    @State private var settings = false
    @State private var browsing = false
    @ObservedObject private var links = Links.shared
    @State private var selection: UInt32?
    @State private var entries: [Sighting] = []
    @ScaledMetric(relativeTo: .largeTitle) private var titleSize = 66.0
    @State private var offset: CGFloat = 0

    private var active: Bool { playing && !settings && !browsing && phase == .active }

    var body: some View {
        ZStack {
            LinearGradient(colors: [Color(white: 0.12), Color(white: 0.045)],
                           startPoint: .top, endPoint: .bottom).ignoresSafeArea()
            if playing { game } else { title }
        }
        // The Bestiary's search has a keyboard. What is under the sheet stays as it is.
        .ignoresSafeArea(.keyboard)
        .sensoryFeedback(.selection, trigger: browsing) { _, open in haptics && open }
        .sensoryFeedback(.selection, trigger: settings) { _, open in haptics && open }
        .sheet(isPresented: $browsing) {
            Bestiary(entries: entries, haptics: haptics, accompany: session.accompany,
                     path: selection.map { [$0] } ?? []).id(selection)
                .presentationDragIndicator(.visible)
        }
        .sheet(isPresented: $settings) {
            NavigationStack {
                Form {
                    Section {
                        Toggle("Sound", systemImage: "speaker.wave.2", isOn: $sound)
                        Toggle("Haptics", systemImage: "hand.tap", isOn: $haptics)
                            .sensoryFeedback(.selection, trigger: haptics) { _, enabled in enabled }
                        Toggle("Still", systemImage: "pause.circle", isOn: $still)
                    } footer: {
                        Text("Still skips camera animation. Reduce Motion also enables Still.")
                    }
                    Section("Controls") {
                        Label("Walk forward or back", systemImage: "arrow.up.arrow.down")
                        Label("Turn or change pages", systemImage: "arrow.left.arrow.right")
                        Text("Drag across the picture to look around. Swipe through pages while reading.")
                        Text("A   Reach, choose or continue")
                        Text("B   Open the book or go back")
                    }
                }
                .navigationTitle("Settings")
                .navigationBarTitleDisplayMode(.inline)
                .toolbar { Button("Done") { settings = false } }
            }
            .presentationDragIndicator(.visible)
        }
        // After the sheets, so that they have it too.
        .tint(brass)
        #if STRATA_PROBE
        .onAppear { playing = session.replay() }
        #else
        .onAppear {
            session.open(still: still || reduced, sound: sound)
            #if DEBUG && PLATFORM && targetEnvironment(simulator)
            if CommandLine.arguments.contains("-platform-proof") {
                Task { try! await Proof.run(session, scale: scale) }
                return
            }
            #endif
            followLink()
        }
        .onOpenURL { links.pending = $0 }
        .onContinueUserActivity(CSSearchableItemActionType) { activity in
            if let id = activity.userInfo?[CSSearchableItemActivityIdentifier] as? String {
                links.pending = URL(string: id)
            }
        }
        .onChange(of: links.pending) { followLink() }
        #endif
        .onChange(of: active) {
            if active {
                #if STRATA_PROBE
                guard session.profiling else { return }
                #else
                session.still = still || reduced
                session.sound = sound
                session.haptics = haptics
                #endif
                session.resumeClock()
            } else {
                session.pause()
                offset = 0
            }
        }
        .onChange(of: reduced) { session.still = still || reduced }
    }

    private func followLink() {
        guard let url = links.pending else { return }
        links.pending = nil
        let card = World.read()?.discovered.first { $0.link == url }
        guard url == Links.resume || card != nil else { return }
        settings = false
        if session.image == nil {
            guard session.resume, session.goOn() else { return }
        }
        playing = true
        guard let card else { browsing = false; return }
        let live = session.sightings()
        guard live.contains(where: { $0.id == card.id }) else { return }
        session.pause()
        entries = live
        selection = card.id
        browsing = true
    }

    private var bestiary: some View {
        Button("Bestiary", systemImage: "book.closed") {
            session.pause()
            selection = nil
            entries = session.sightings()
            browsing = true
        }
        .frame(minHeight: 48)
    }

    private var title: some View {
        ScrollView {
            menu.frame(maxWidth: .infinity).padding(.vertical, 20)
        }
        .defaultScrollAnchor(.center, for: .alignment)
        .scrollBounceBehavior(.basedOnSize)
    }

    private var menu: some View {
        VStack(spacing: 22) {
            Image(systemName: "square.3.layers.3d")
                .font(.system(size: 56, weight: .thin)).foregroundStyle(brass)
            Text("Strata").font(.system(size: titleSize, weight: .medium, design: .serif))
                .minimumScaleFactor(0.5).lineLimit(1)
            Text(session.notice).font(.subheadline).foregroundStyle(.secondary)
                .multilineTextAlignment(.center).frame(minHeight: 44).padding(.horizontal, 32)
                .accessibilityIdentifier("Notice")
            if session.image != nil {
                choice("Resume", first: true) { session.notice = ""; playing = true }
                choice("Save", first: false) { session.save() }
            } else {
                if session.resume || session.locked { choice("Continue", first: true) { playing = session.goOn() } }
                // Never begin over a journey that may still be there to go on with.
                if !session.locked {
                    choice("Begin", first: !session.resume) { session.begin(); playing = true }
                }
            }
            bestiary
            Button("Settings", systemImage: "gearshape") { settings = true }
                .frame(minHeight: 48)
        }
    }

    private func choice(_ name: String, first: Bool, does: @escaping () -> Void) -> some View {
        Button(action: does) {
            Text(name).font(.headline).foregroundStyle(first ? .black : brass).frame(minWidth: 174)
        }
        .buttonStyle(.borderedProminent).controlSize(.extraLarge)
        .tint(first ? brass : Color(white: 0.17))
    }

    private var game: some View {
        GeometryReader { proxy in
            let factor = floor(min(proxy.size.width * scale / 400,
                                   (proxy.size.height - 300) * scale / 240))
            VStack(spacing: 0) {
                HStack {
                    Button("Menu", systemImage: "pause.fill") { playing = false }
                    Spacer()
                    bestiary
                    Spacer()
                    Button("Settings", systemImage: "gearshape") { settings = true }
                }
                .labelStyle(.iconOnly).buttonStyle(.bordered).controlSize(.large)
                .dynamicTypeSize(...DynamicTypeSize.xxxLarge)
                .padding(.horizontal, 20).frame(height: 72)
                Spacer().frame(height: round(proxy.size.height * 0.065))
                if let image = session.image {
                    Image(decorative: image, scale: 1)
                        .resizable().interpolation(.none)
                        .frame(width: 400 * factor / scale, height: 240 * factor / scale)
                        .shadow(color: .black.opacity(0.5), radius: 14, y: 6)
                        .contentShape(Rectangle())
                        .gesture(drag)
                        .accessibilityElement()
                        .accessibilityIdentifier("World")
                        .accessibilityLabel(session.words)
                        .accessibilityValue(session.evidence)
                }
                Label(session.state.country != 0 ? "Drag to look around" : "Swipe to turn pages",
                      systemImage: "hand.draw")
                    .font(.subheadline).foregroundStyle(.secondary)
                    .lineLimit(1).minimumScaleFactor(0.6)
                    .padding(.top, 18)
                Spacer()
                deck
                Spacer().frame(height: round(proxy.size.height * 0.105))
            }
            .frame(width: proxy.size.width)
        }
    }

    private var drag: some Gesture {
        DragGesture(minimumDistance: 12).onChanged { value in
            let x = value.translation.width
            guard session.state.country != 0, abs(x) > abs(value.translation.height) else { return }
            session.look((offset - x) * 0.55)
            offset = x
        }.onEnded { value in
            let x = value.translation.width
            if session.state.country == 0 && offset == 0 && abs(x) >= 44 && abs(x) > abs(value.translation.height) {
                session.look(x < 0 ? 45 : -45)
            }
            offset = 0
        }
    }

    private func key(_ bit: UInt32, _ name: String, _ icon: String = "") -> some View {
        let size: CGFloat = icon.isEmpty ? 68 : 54
        return Key(session: session, bit: bit, name: name, icon: icon)
            .frame(width: size, height: size)
    }

    private var deck: some View {
        HStack {
            ZStack {
                RoundedRectangle(cornerRadius: 18).fill(Color(white: 0.155))
                    .frame(width: 50, height: 104)
                RoundedRectangle(cornerRadius: 18).fill(Color(white: 0.155))
                    .frame(width: 104, height: 50)
                Circle().fill(Color(white: 0.105)).frame(width: 22, height: 22)
                key(4, "Up", "chevron.up").offset(y: -54)
                key(8, "Down", "chevron.down").offset(y: 54)
                key(1, "Left", "chevron.left").offset(x: -54)
                key(2, "Right", "chevron.right").offset(x: 54)
            }.frame(width: 162, height: 162)
            Spacer()
            HStack(spacing: 8) {
                key(16, "B").offset(y: 22)
                key(32, "A").offset(y: -22)
            }
        }.padding(.horizontal, 20)
    }
}

// UIKit delivers down, release and cancellation independently of SwiftUI redraws.
private struct Key: UIViewRepresentable {
    let session: Session
    let bit: UInt32
    let name: String
    let icon: String

    func makeUIView(context: Context) -> UIButton {
        let button = PadButton(type: .custom)
        var config = UIButton.Configuration.filled()
        config.cornerStyle = icon.isEmpty ? .capsule : .large
        config.baseBackgroundColor = bit == 32 ? UIColor(brass) : UIColor(white: 0.2, alpha: 1)
        config.baseForegroundColor = bit == 32 ? .black : .white
        if icon.isEmpty {
            config.attributedTitle = AttributedString(name, attributes: AttributeContainer().font(.title2.bold()))
        } else {
            config.image = UIImage(systemName: icon)
        }
        button.configuration = config
        button.accessibilityLabel = name
        button.accessibilityIdentifier = name
        button.addAction(UIAction { _ in session.press(bit) }, for: .touchDown)
        button.addAction(UIAction { _ in session.release(bit) },
                         for: [.touchUpInside, .touchUpOutside, .touchCancel, .touchDragExit])
        button.activate = { session.press(bit); session.release(bit) }
        return button
    }
    func updateUIView(_ button: UIButton, context: Context) {}
}

private final class PadButton: UIButton {
    var activate: (() -> Void)?
    override func accessibilityActivate() -> Bool {
        activate?()
        return true
    }
}
