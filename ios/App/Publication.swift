import Foundation
import WidgetKit
import CoreSpotlight

// Main-thread writer. Nothing in the group is a game input.
final class Publication {
    private var last = World.read()
    private var preferred: UInt32?
    private var indexing: Task<Void, Never>?
    private var visits: UInt = 0
    private var arrivalHour: String?
    private var current = ""
    private var sound: UInt32 = 0
    private var count: UInt32 = 0

    func observe(_ frame: DisplayState, reading: Reading, visit: Bool = false, fresh: Bool = false,
                 choice: UInt32? = nil, entries: () -> [Sighting]) {
        #if STRATA_PROBE
        return
        #else
        guard frame.title == 0, frame.sightings > 0 else { return }
        let hour = withUnsafeBytes(of: reading.hour) {
            String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self)
        }
        guard visit || choice != nil || count != frame.sightings || current != hour ||
                (reading.turning != 0 && reading.turning != sound) else { return }
        if visit {
            if visits == 0 {
                preferred = fresh ? nil : last?.companion.id
                visits = fresh ? 0 : last?.visits ?? 0
            }
            arrivalHour = hour
            visits &+= 1
        }
        if hour != current && count != 0 { sound = 0 }
        if reading.turning != 0 { sound = reading.turning }
        let cards = entries()
        guard let file = World.file,
              let card = cards.first(where: { $0.id == (choice ?? preferred) }) ?? cards.first,
              let ink = card.ink else { return }
        let world = World(discovered: cards.map { Creature(id: $0.id, name: $0.name) },
                          companion: Creature(id: card.id, name: card.name), ink: ink,
                          hour: hour, sound: sound, visits: visits, arrivalHour: arrivalHour)
        do {
            try JSONEncoder().encode(world).write(to: file, options: .atomic)
        } catch {
            return
        }
        if visit || last?.discovered != world.discovered {
            donate(world.discovered)
        }
        preferred = card.id
        count = frame.sightings
        current = hour
        last = world
        WidgetCenter.shared.reloadTimelines(ofKind: World.kind)
        #endif
    }

    // Serialize replacements so an old completion can't repopulate a new journey.
    private func donate(_ cards: [Creature]) {
        let previous = indexing
        indexing = Task {
            await previous?.value
            let index = CSSearchableIndex.default()
            let domain = "strata.discoveries"
            do {
                try await index.deleteSearchableItems(withDomainIdentifiers: [domain])
                let items = cards.map { card in
                    let attributes = CSSearchableItemAttributeSet(contentType: .text)
                    attributes.title = card.name
                    attributes.contentDescription = "Strata · Bestiary"
                    return CSSearchableItem(uniqueIdentifier: card.link.absoluteString,
                                            domainIdentifier: domain, attributeSet: attributes)
                }
                try await index.indexSearchableItems(items)
            } catch {
                // Spotlight may be unavailable. Retry the full set next visit.
            }
        }
    }
}
