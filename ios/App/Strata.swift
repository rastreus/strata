import SwiftUI

@main
struct Strata: App {
    var body: some Scene { WindowGroup { Console().preferredColorScheme(.dark) } }
}

private let brass = Color(red: 0.92, green: 0.77, blue: 0.51)

struct Console: View {
    @StateObject private var session = Session()
    @Environment(\.scenePhase) private var phase
    @Environment(\.displayScale) private var scale
    @Environment(\.accessibilityReduceMotion) private var reduced
    @AppStorage("still") private var still = false
    @AppStorage("sound") private var sound = true
    @State private var playing = false
    @State private var settings = false
    @State private var offset: CGFloat = 0

    private var active: Bool { playing && !settings && phase == .active }

    var body: some View {
        ZStack {
            LinearGradient(colors: [Color(white: 0.12), Color(white: 0.045)],
                           startPoint: .top, endPoint: .bottom).ignoresSafeArea()
            if playing { game } else { title }
        }
        .tint(brass)
        .sheet(isPresented: $settings) {
            NavigationStack {
                Form {
                    Section {
                        Toggle("Sound", isOn: $sound)
                        Toggle("Still", isOn: $still)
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
            .presentationDetents([.medium, .large])
        }
        .onAppear { session.open(still: still || reduced, sound: sound) }
        .onChange(of: active) {
            if active {
                session.still = still || reduced
                session.sound = sound
                session.resumeClock()
            } else {
                session.pause()
                offset = 0
            }
        }
        .onChange(of: reduced) { session.still = still || reduced }
    }

    private var title: some View {
        VStack(spacing: 22) {
            Spacer()
            Image(systemName: "square.3.layers.3d")
                .font(.system(size: 56, weight: .thin)).foregroundStyle(brass)
            Text("Strata").font(.system(size: 66, weight: .medium, design: .serif))
            Spacer()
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
            Button("Settings", systemImage: "gearshape") { settings = true }
                .frame(minHeight: 48)
            Spacer().frame(height: 46)
        }
    }

    private func choice(_ name: String, first: Bool, does: @escaping () -> Void) -> some View {
        Button(action: does) {
            Text(name).font(.headline).foregroundStyle(first ? .black : brass).frame(width: 174)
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
                    Text("Strata").font(.system(.title2, design: .serif))
                    Spacer()
                    Button("Settings", systemImage: "gearshape") { settings = true }
                }
                .labelStyle(.iconOnly).buttonStyle(.bordered).controlSize(.large)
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
