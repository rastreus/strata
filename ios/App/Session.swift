import SwiftUI

@MainActor
final class Session: NSObject, ObservableObject {
    @Published var image: CGImage?
    private(set) var words = ""
    private(set) var state = DisplayState()
    private var game: OpaquePointer?
    private var link: CADisplayLink?
    private var edges: [UInt32] = []
    private var held: UInt32 = 0
    private var turn: Float = 0
    private var nextTick = 0.0
    private var ticks: UInt64 = 0
    var still = false
    var sound = true

    var evidence: String {
        #if DEBUG
        if CommandLine.arguments.contains("-replay") {
            return [Int(state.country), Int(state.talk), Int(state.told), Int(state.x),
                    Int(state.y), Int(state.angle), Int(state.leaf)].map(String.init).joined(separator: ",")
        }
        #endif
        return ""
    }

    func resume() {
        guard link == nil else { return }
        if game == nil {
            var seed = UInt32.random(in: 1...999999)
            #if DEBUG
            if CommandLine.arguments.contains("-replay") { seed = 42 }
            #endif
            game = journey_create(seed, still, sound)
            present()
        }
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
        if now - nextTick > 0.1 { nextTick = now }
        while now >= nextTick {
            nextTick += 1.0 / 30
            ticks += 1
            let ready = state.crossing == 0
            let key = ready && !edges.isEmpty ? edges.removeFirst() : 0
            let delta = ready && key == 0 ? turn : 0
            turn -= delta
            if journey_tick(game, key, held, delta, UInt32(truncatingIfNeeded: ticks * 1000 / 30), still, sound) {
                present()
            }
        }
    }

    private func present() {
        let frame = journey_frame(game)
        precondition(frame.stride == 52 && frame.count == 240 * 52)
        state = frame.display
        words = String(cString: frame.words)
        let copy = Data(bytes: frame.bits, count: Int(frame.count))
        image = CGImage(width: 400, height: 240, bitsPerComponent: 1, bitsPerPixel: 1,
                        bytesPerRow: 52, space: CGColorSpaceCreateDeviceGray(),
                        bitmapInfo: [], provider: CGDataProvider(data: copy as CFData)!,
                        decode: nil, shouldInterpolate: false, intent: .defaultIntent)
    }
}
