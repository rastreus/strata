import Foundation

struct Creature: Codable, Equatable, Identifiable, Sendable {
    let id: UInt32
    let name: String

    var link: URL { URL(string: "strata://book/\(id)")! }
}

struct World: Codable, Equatable, Sendable {
    let discovered: [Creature]
    let companion: Creature
    let ink: Data
    let hour: String
    let sound: UInt32
    let visits: UInt
    let arrivalHour: String?

    static let kind = "StrataCompanion"
    static var file: URL? {
        FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: "group.com.rastreus.strata.sim")?
            .appending(path: "world-v1.json")
    }

    static func read(from url: URL? = file) -> World? {
        guard let url, let data = try? Data(contentsOf: url),
              let world = try? JSONDecoder().decode(Self.self, from: data),
              world.discovered.contains(world.companion), world.ink.count == 2048,
              world.sound <= 6 else { return nil }
        return world
    }

    var news: String {
        switch sound {
        case 1: "A glass rang by the Roundel."
        case 2: "A glass rang far away."
        case 3: "Clapping, and then plates."
        case 4: "Far away, a crowd clapped."
        case 5: "Market shutters went up."
        case 6: "Everyone in the grass stood still."
        default:
            if hour.isEmpty { "No hour has struck." }
            else if arrivalHour == hour { "Still \(hour)." }
            else { "The hour turned to \(hour)." }
        }
    }

    static func answer(_ world: World?) -> String {
        guard let world else { return "No word from a journey yet." }
        if world.hour.isEmpty || world.sound == 0 { return world.news }
        return "\(world.hour). \(world.news)"
    }
}
