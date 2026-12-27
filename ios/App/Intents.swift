import AppIntents
import SwiftUI

// Queue a link even if the scene hasn't appeared yet.
@MainActor final class Links: ObservableObject {
    static let shared = Links()
    @Published var pending: URL?
    static let resume = URL(string: "strata://continue")!
}

struct ContinueJourney: AppIntent {
    static let title: LocalizedStringResource = "Continue Strata"
    static var supportedModes: IntentModes { .foreground }

    @MainActor func perform() async throws -> some IntentResult {
        Links.shared.pending = Links.resume
        return .result()
    }
}

struct WorldNews: AppIntent {
    static let title: LocalizedStringResource = "What happened in the world?"

    func perform() async throws -> some IntentResult & ReturnsValue<String> & ProvidesDialog {
        let answer = World.answer(World.read())
        return .result(value: answer, dialog: "\(answer)")
    }
}

struct KnownCreature: AppEntity {
    static let typeDisplayRepresentation: TypeDisplayRepresentation = "Discovered creature"
    static let defaultQuery = Sightings()
    let id: String
    let name: String
    var displayRepresentation: DisplayRepresentation { DisplayRepresentation(title: "\(name)") }
}

struct Sightings: EntityStringQuery {
    func suggestedEntities() async throws -> [KnownCreature] {
        World.read()?.discovered.map { KnownCreature(id: String($0.id), name: $0.name) } ?? []
    }

    func entities(for identifiers: [String]) async throws -> [KnownCreature] {
        try await suggestedEntities().filter { identifiers.contains($0.id) }
    }

    func entities(matching string: String) async throws -> [KnownCreature] {
        try await suggestedEntities().filter { $0.name.localizedStandardContains(string) }
    }
}

struct OpenCreature: AppIntent {
    static let title: LocalizedStringResource = "Open a Bestiary card"
    static var supportedModes: IntentModes { .foreground }
    @Parameter(title: "Creature") var creature: KnownCreature

    @MainActor func perform() async throws -> some IntentResult {
        if let card = World.read()?.discovered.first(where: { String($0.id) == creature.id }) {
            Links.shared.pending = card.link
        }
        return .result()
    }
}

struct StrataShortcuts: AppShortcutsProvider {
    static var appShortcuts: [AppShortcut] {
        AppShortcut(intent: ContinueJourney(), phrases: ["Continue \(.applicationName)"],
                    shortTitle: "Continue", systemImageName: "play")
        AppShortcut(intent: WorldNews(), phrases: ["What happened in \(.applicationName)"],
                    shortTitle: "World news", systemImageName: "ear")
        AppShortcut(intent: OpenCreature(), phrases: ["Open the Bestiary in \(.applicationName)"],
                    shortTitle: "Open card", systemImageName: "book.closed")
    }
}
