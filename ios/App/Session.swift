import SwiftUI
import UIKit

@MainActor
final class Session: NSObject, ObservableObject {
    @Published var image: CGImage?
    /// A journey is on the disk, or one may be there that cannot be read just now.
    @Published private(set) var resume = false
    @Published private(set) var locked = false
    /// Said on the title until something else is done.
    @Published var notice = ""
    private(set) var words = ""
    private(set) var state = DisplayState()
    private var game: OpaquePointer?
    private var link: CADisplayLink?
    private var edges: [UInt32] = []
    private var held: UInt32 = 0
    private var turn: Float = 0
    private var nextTick = 0.0
    private var ticks: UInt64 = 0
    private let publication = Publication()

    private var reading: Reading {
        var result = Reading()
        #if !STRATA_PROBE
        if let game { phone_reading(game, &result) }
        #endif
        return result
    }

    func accompany(_ id: UInt32) {
        publication.observe(state, reading: reading, choice: id, entries: sightings)
    }

    @objc private func visit() {
        publication.observe(state, reading: reading, visit: true, entries: sightings)
    }

    var still = false
    var sound = true
    var haptics = true

    func sightings() -> [Sighting] {
        guard let game, state.sightings > 0 else { return [] }
        var cards = Array(repeating: Discovery(), count: Int(state.sightings))
        let count = journey_cards(game, &cards, state.sightings)
        return cards.prefix(Int(count)).map(Sighting.init)
    }

    var evidence: String {
        #if DEBUG
        if CommandLine.arguments.contains("-replay") {
            return [Int(state.country), Int(state.talk), Int(state.told), Int(state.x),
                    Int(state.y), Int(state.angle), Int(state.leaf)].map(String.init).joined(separator: ",")
        }
        #endif
        return ""
    }

    /// The title, with what the disk has to go on with.
    func open(still: Bool, sound: Bool) {
        guard game == nil else { return }
        self.still = still
        self.sound = sound
        #if DEBUG
        rehearse()
        #endif
        game = journey_create(still, sound)
        look()
        // The app may be ended without a word at any time after this one.
        NotificationCenter.default.addObserver(self, selector: #selector(visit),
            name: UIApplication.willEnterForegroundNotification, object: nil)
        for name in [UIApplication.didEnterBackgroundNotification, UIApplication.willTerminateNotification] {
            NotificationCenter.default.addObserver(self, selector: #selector(leave), name: name, object: nil)
        }
    }

    func begin() {
        notice = ""
        var seed = UInt32.random(in: 1...999999)
        #if DEBUG
        if CommandLine.arguments.contains("-replay") { seed = UInt32(option("-seed") ?? "") ?? 42 }
        #endif
        journey_begin(game, seed)
        present(visit: true, fresh: true)
    }

    /// The first choice of the game's own title, by the game's own button.
    func goOn() -> Bool {
        notice = ""
        let went = journey_continue(game, millis)
        look()
        if went {
            present(visit: true)
            return true
        }
        notice = locked ? "Your journey cannot be read just now. It has been left as it is. Try again in a moment."
                        : "That journey does not open."
        return false
    }

    func save() {
        notice = journey_save(game, millis) ? "Saved." : "The save failed."
        look()
    }

    @objc private func leave() { if state.title == 0 { journey_leave(game) } }

    private func look() {
        state = journey_frame(game).display
        resume = state.resume != 0
        locked = storage_locked()
    }

    private var millis: UInt32 { UInt32(truncatingIfNeeded: ticks * 1000 / 30) }

    #if DEBUG
    private func option(_ name: String) -> String? {
        let all = CommandLine.arguments
        guard let at = all.firstIndex(of: name), at + 1 < all.count else { return nil }
        return all[at + 1]
    }

    /// For the lanes: an empty disk, or one that refuses to rename over a file, and
    /// the call at which the app is to die, as W7 for the seventh after a save opens.
    private func rehearse() {
        if CommandLine.arguments.contains("-fresh"),
           let home = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first {
            try? FileManager.default.removeItem(at: home.appendingPathComponent("Journey"))
        }
        let cut = option("-cut") ?? ""
        storage_fault(CommandLine.arguments.contains("-refuse"),
                      cut.first.flatMap { $0.asciiValue }.map { CChar($0) } ?? 0, Int32(cut.dropFirst()) ?? -1)
    }
    #endif

    func resumeClock() {
        guard link == nil, game != nil, state.title == 0 else { return }
        nextTick = 0
        let clock = CADisplayLink(target: self, selector: #selector(update))
        clock.add(to: .main, forMode: .common)
        link = clock
    }

    func pause() {
        link?.invalidate()
        link = nil
        edges.removeAll()
        held = 0
        turn = 0
        journey_quiet()
    }

    deinit { if let game { journey_destroy(game) } }

    func press(_ key: UInt32) {
        guard link != nil, held & key == 0 else { return }
        held |= key
        edges.append(key)
    }

    func release(_ key: UInt32) { held &= ~key }

    func look(_ degrees: CGFloat) {
        if link != nil { turn += Float(degrees) }
    }

    @objc private func update(_ display: CADisplayLink) {
        // Keep the Blood easing and repeat clock at 30 Hz even on ProMotion.
        // Discard a long stall instead of replaying a backlog of held steps.
        let now = display.timestamp
        #if STRATA_PROBE
        if let lastRefresh {
            missed += max(0, Int(((now - lastRefresh) / display.duration).rounded()) - 1)
        }
        lastRefresh = now
        #endif
        if now - nextTick > 0.1 { nextTick = now }
        while now >= nextTick {
            nextTick += 1.0 / 30
            #if STRATA_PROBE
            if !sample() { return }
            #else
            _ = tick()
            #endif
        }
    }

    private func tick() -> Bool {
        ticks += 1
        let ready = state.crossing == 0
        let key = ready && !edges.isEmpty ? edges.removeFirst() : 0
        let delta = ready && key == 0 ? turn : 0
        turn -= delta
        guard journey_tick(game, key, held, delta, millis, still, sound) else { return false }
        present()
        return true
    }

    #if STRATA_PROBE
    private let home = URL.documentsDirectory
    private(set) var profiling = false

    // One process per prefix. No display-link updates between the last
    // button, copying the layers, Save and the host's portrait capture.
    func replay() -> Bool {
        let script = CommandLine.arguments.last!
        profiling = script == "profile"
        open(still: !profiling, sound: profiling)
        precondition(goOn())
        // Continue can show the crossing plate for one update. Finish it before input.
        if state.crossing != 0 { precondition(tick()) }
        precondition(state.crossing == 0 && state.country == 1 && state.told == 0)
        if profiling {
            try! Data().write(to: home.appending(path: "ready"))
            return true
        }
        let keys: [Character: UInt32] = ["L": 1, "R": 2, "U": 4, "D": 8]
        precondition(script.first == "A")
        for button in script.dropFirst() {
            if button == "U" || button == "D" { probe_arm() }
            edges.append(keys[button]!)
            precondition(tick())
        }
        if script.last == "U" || script.last == "D" {
            precondition(state.country == 1 && state.told == 1)
            try! Data(bytes: probe_country()!, count: 12480).write(to: home.appending(path: "country.bin"))
            let composed = image!.dataProvider!.data! as Data
            try! composed.write(to: home.appending(path: "composed.bin"))
        }
        precondition(journey_save(game, millis))
        try! Data(script.utf8).write(to: home.appending(path: "done"), options: .atomic)
        return true
    }

    private let trace: [UInt32] = [2,0,0,0,0, 1,0,0,0,0, 8,4,16,16]
    private var scheduled: UInt32 = 0
    private var samples = 0
    private var lastRefresh: Double?
    private var missed = 0
    private var rows = "run\ttick\tkey\tchanged\tus\tmissed\n"

    private func sample() -> Bool {
        let i = samples, length = trace.count * 4
        samples += 1
        let button = trace[i % trace.count]
        if button != 0 { edges.append(button) }
        let start = CACurrentMediaTime()
        let changed = tick()
        let us = Int(((CACurrentMediaTime() - start) * 1e6).rounded())
        rows += "\(i / length)\t\(i % length)\t\(button)\t\(changed ? 1 : 0)\t\(us)\t\(missed)\n"
        missed = 0
        if button != 0 { precondition(changed) }
        if i % trace.count == 10 { precondition(state.x == 9 && state.y == 11) }
        if i % trace.count == 12 { precondition(state.bookPage > 0) }
        if i % trace.count == 13 {
            precondition(state.country == 1 && state.x == 9 && state.y == 10)
            precondition(Int(state.told) == 2 * (1 + i / trace.count))
        }
        if samples.isMultiple(of: length) {
            precondition(probe_scheduled() > scheduled)
            scheduled = probe_scheduled()
        }
        guard i + 1 == 6 * length else { return true }
        pause()
        var usage = rusage()
        precondition(getrusage(RUSAGE_SELF, &usage) == 0)
        try! Data(String(usage.ru_maxrss).utf8).write(to: home.appending(path: "peak-bytes"))
        try! Data(rows.utf8).write(to: home.appending(path: "trace.tsv"), options: .atomic)
        return false
    }
    #endif

    private func present(visit: Bool = false, fresh: Bool = false) {
        let frame = journey_frame(game)
        precondition(frame.stride == 52 && frame.count == 240 * 52)
        let previous = state
        state = frame.display
        publication.observe(state, reading: reading, visit: visit, fresh: fresh, entries: sightings)
        if haptics && link != nil {
            if state.sightings > previous.sightings {
                UINotificationFeedbackGenerator().notificationOccurred(.success)
            } else if state.bookPage != previous.bookPage || state.leaf != previous.leaf {
                UIImpactFeedbackGenerator(style: .soft).impactOccurred(intensity: 0.5)
            } else if state.selection != previous.selection {
                UISelectionFeedbackGenerator().selectionChanged()
            }
        }
        resume = state.resume != 0
        words = String(cString: frame.words)
        let copy = Data(bytes: frame.bits, count: Int(frame.count))
        image = CGImage(width: 400, height: 240, bitsPerComponent: 1, bitsPerPixel: 1,
                        bytesPerRow: 52, space: CGColorSpaceCreateDeviceGray(),
                        bitmapInfo: [], provider: CGDataProvider(data: copy as CFData)!,
                        decode: nil, shouldInterpolate: false, intent: .defaultIntent)
    }
}
