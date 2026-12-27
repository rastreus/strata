import SwiftUI
import UIKit

/// Where the game's picture is on the screen. This view owns the layer and says how large it is.
/// From the bytes of a frame to the display the work is BloodKit's, through ios/Surface.
@MainActor
final class Surface: UIView {
    static let width = CGFloat(PictureWidth)
    static let height = CGFloat(PictureHeight)

    override class var layerClass: AnyClass { CAMetalLayer.self }
    private var kit: UInt64 = 0

    init() {
        super.init(frame: .zero)
        // Drags belong to the SwiftUI view around this one.
        isUserInteractionEnabled = false
        kit = surface_open(Unmanaged.passUnretained(layer).toOpaque(),
                           UInt32(PictureWidth), UInt32(PictureHeight), UInt32(PictureStride))
        precondition(kit != 0, "Metal cannot be had")
    }

    required init?(coder: NSCoder) { fatalError() }

    deinit { surface_close(kit) }

    /// The bytes are copied before this returns. Before there is a place for them they are kept.
    func draw(_ frame: Picture) {
        precondition(Int(frame.stride) == PictureStride && Int(frame.count) == PictureBytes)
        surface_draw(kit, frame.bits, Int(frame.count))
    }

    /// The newest frame again, for a layer that is new to the screen or back on it.
    func show() {
        let factor = (bounds.width * traitCollection.displayScale / Self.width).rounded()
        if window != nil, factor > 0 { surface_show(kit, UInt32(factor)) }
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        show()
    }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        setNeedsLayout()
    }

    #if STRATA_PROBE
    /// What the GPU read for the newest frame, once it has finished every one of them.
    func read() -> Data {
        var bits = [UInt8](repeating: 0, count: Int(PictureBytes))
        precondition(surface_read(kit, &bits, bits.count) == 0, "the GPU lost a frame")
        return Data(bits)
    }
    #endif
}

struct Glass: UIViewRepresentable {
    let surface: Surface
    func makeUIView(context: Context) -> Surface { surface }
    func updateUIView(_ view: Surface, context: Context) {}
}
