#if DEBUG && targetEnvironment(simulator)
import AppIntents
import SwiftUI
import WidgetKit

// Simulator lane only. Exercise the actual shell publication and the same views
// the extension renders, without having to configure SpringBoard by hand.
enum Proof {
    @MainActor static func run(_ session: Session, scale: CGFloat) async throws {
        if CommandLine.arguments.contains("-visit") {
            precondition(session.goOn())
            let world = World.read()!
            let other = world.discovered.first { $0 != world.companion }!
            let before = session.state.told
            session.accompany(other.id)
            precondition(World.read()?.companion == other && session.state.told == before)
            session.accompany(world.companion.id)
            precondition(World.read() == world)
            try finish("choice=\(other.name) restored=\(world.companion.name) answer=\(World.answer(world))")
            return
        }
        session.begin()
        let before = session.state.told
        let world = World.read()!
        precondition(world.discovered.map(\.id) == [1] && world.companion.id == 1)
        precondition(world.hour.isEmpty && world.sound == 0)
        let entities = try await Sightings().entities(for: ["1", "2"])
        precondition(entities.map(\.id) == ["1"])
        let answer = try await WorldNews().perform()
        precondition(answer.value == world.news)
        let open = OpenCreature()
        open.creature = KnownCreature(id: "2", name: "Unseen")
        _ = try await open.perform()
        precondition(Links.shared.pending == nil)
        open.creature = entities[0]
        _ = try await open.perform()
        precondition(Links.shared.pending == world.companion.link)
        Links.shared.pending = nil
        _ = try await ContinueJourney().perform()
        precondition(Links.shared.pending == Links.resume)
        Links.shared.pending = nil
        precondition(session.state.told == before && World.read() == world)

        let base = URL.documentsDirectory
        let bytes = try Data(contentsOf: World.file!)
        let scratch = base.appending(path: "partial")
        for end in [0, bytes.count / 2, bytes.count - 1] {
            try bytes.prefix(end).write(to: scratch)
            precondition(World.read(from: scratch) == nil && World.read() == world)
        }
        for bad in ["0", "65", "01", "1?note=extra", "1#other", "../1"] {
            precondition(Invitation.number(URL(string: "https://strata.example/creature/" + bad)!) == nil)
        }
        for id: UInt32 in 1...64 { precondition(Invitation.number(Invitation.url(id)) == id) }

        // This fixture never goes to the group. It exercises a distant wedding
        // sound with the companion actually seen at Begin.
        let noon = World(discovered: world.discovered, companion: world.companion, ink: world.ink,
                         hour: "Day 1 · Noon", sound: 2, visits: world.visits, arrivalHour: "Day 1 · Morning")
        let entries = Almanac().moments(at: Date(timeIntervalSince1970: 0), world: noon)
        precondition(entries.count == 4)
        for i in 1..<entries.count {
            precondition(entries[i].date.timeIntervalSince(entries[i-1].date) == 10800)
            precondition(entries[i].resting != entries[i-1].resting && entries[i].world == noon)
        }
        let first = Almanac().moments(at: .now, world: world)[0]
        for (label, moment) in [("opening", first), ("noon", entries[0]), ("later", entries[1])] {
            for (family, width, height) in [(WidgetFamily.systemSmall, 158, 158),
                                            (.systemMedium, 338, 158), (.accessoryRectangular, 160, 72)] {
                let view = AlmanacView(entry: moment, family: family)
                    .padding(family == .accessoryRectangular ? 2 : 14)
                    .frame(width: CGFloat(width), height: CGFloat(height))
                    .background(.background)
                    .environment(\.colorScheme, family == .accessoryRectangular ? .dark : .light)
                let renderer = ImageRenderer(content: view)
                renderer.scale = scale
                try renderer.uiImage!.pngData()!.write(to: base.appending(path: "\(label)-\(width).png"))
            }
        }
        let report = "seen=1 unseen=denied links=2 cuts=3 cards=64 timeline=0,3,6,9h answer=\(world.news)"
        try finish(report)
        _ = try await open.perform()
    }

    private static func finish(_ report: String) throws {
        let path = URL.documentsDirectory.appending(path: "platform-passed")
        try Data(report.utf8).write(to: path, options: .atomic)
    }
}
#endif
