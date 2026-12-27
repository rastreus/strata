import SwiftUI

private struct PublicCard: Decodable {
    let name, description: String
    let hash: UInt32

    static let cards: [Self] = {
        guard let url = Bundle.main.url(forResource: "cards", withExtension: "json", subdirectory: "Art"),
              let data = try? Data(contentsOf: url),
              let cards = try? JSONDecoder().decode([Self].self, from: data), cards.count == 64 else { return [] }
        return cards
    }()
}

@main struct StrataClip: App {
    @State private var number: UInt32?
    @State private var turned = false

    var body: some Scene {
        WindowGroup {
            ScrollView {
                VStack(spacing: 24) {
                    Text("STRATA").font(.caption.bold()).tracking(5)
                    if let number, !PublicCard.cards.isEmpty {
                        let card = PublicCard.cards[Int(number) - 1]
                        Text(String(format: "№ %03u", number)).font(.caption.monospacedDigit())
                        Button { turned.toggle() } label: {
                            Group {
                                if turned {
                                    Text(card.description).font(.system(.title2, design: .serif))
                                        .foregroundStyle(.black).padding()
                                } else if let image = Faces.ink(card.hash)?.portrait {
                                    Image(decorative: image, scale: 1).resizable().interpolation(.none)
                                        .scaledToFit().padding()
                                }
                            }
                            .frame(maxWidth: 300, minHeight: 300)
                            .background(.white, in: RoundedRectangle(cornerRadius: 20))
                        }
                        .accessibilityLabel(turned ? card.description : card.name)
                        .accessibilityHint("Turn the card")
                        Text(card.name).font(.system(.largeTitle, design: .serif).italic())
                        Button(turned ? "See the drawing" : "Turn the card") { turned.toggle() }
                    } else {
                        Text("Open a creature card shared from Strata.")
                    }
                    Divider()
                    Text("Meet the others on a journey of your own in the full game of Strata.")
                        .font(.system(.body, design: .serif))
                }.padding(32).multilineTextAlignment(.center)
            }
            .defaultScrollAnchor(.center, for: .alignment)
            .tint(Color(red: 0.92, green: 0.77, blue: 0.51))
            .preferredColorScheme(.dark)
            #if DEBUG && targetEnvironment(simulator)
            // simctl launch passes the scheme URL without a web activity.
            .onAppear {
                if number == nil, let link = ProcessInfo.processInfo.environment["_XCAppClipURL"] {
                    number = URL(string: link).flatMap(Invitation.number)
                }
            }
            #endif
            .onContinueUserActivity(NSUserActivityTypeBrowsingWeb) { activity in
                turned = false
                number = activity.webpageURL.flatMap(Invitation.number)
            }
        }
    }
}
