import SwiftUI
import WidgetKit

struct Moment: TimelineEntry {
    let date: Date
    let world: World?
    let resting: Bool
}

struct Almanac: TimelineProvider {
    func placeholder(in context: Context) -> Moment {
        Moment(date: .now, world: nil, resting: true)
    }

    // The phone can change the pose. Only another publication can change the hour.
    func moments(at date: Date, world: World?) -> [Moment] {
        let hour = Calendar.current.component(.hour, from: date)
        let evening = world?.hour.hasSuffix("Evening") == true
        let returned = world?.visits.isMultiple(of: 2) == true
        return (0..<4).map { step in
            let rest = (hour / 3 + step).isMultiple(of: 2) == (returned != evening)
            return Moment(date: date.addingTimeInterval(Double(step * 10800)), world: world, resting: rest)
        }
    }

    func getSnapshot(in context: Context, completion: @escaping (Moment) -> Void) {
        completion(moments(at: .now, world: World.read())[0])
    }

    func getTimeline(in context: Context, completion: @escaping (Timeline<Moment>) -> Void) {
        completion(Timeline(entries: moments(at: .now, world: World.read()), policy: .atEnd))
    }
}

struct AlmanacView: View {
    let entry: Moment
    let family: WidgetFamily
    @Environment(\.widgetRenderingMode) private var rendering

    private var accessory: Bool { family == .accessoryRectangular }

    private func plate(_ world: World, size: CGFloat) -> some View {
        ZStack(alignment: .bottom) {
            if let face = world.ink.portrait {
                // Tinted and clear Home Screens keep only opacity, and the plate is opaque.
                Image(decorative: face, scale: 1).resizable().interpolation(.none)
                    .widgetAccentedRenderingMode(.fullColor)
                    .frame(width: size, height: size)
                    .clipShape(Circle())
                    .offset(y: entry.resting ? size * 0.08 : 0)
            }
            if !accessory {
                Image(systemName: entry.resting ? "moon.zzz.fill" : "sparkles")
                    .font(.caption2).padding(4)
                    .background(rendering == .fullColor ? AnyShapeStyle(.background) : AnyShapeStyle(.clear), in: Circle())
                    .offset(x: size * (rendering == .fullColor ? 0.37 : 0.58))
            }
        }
        .accessibilityLabel(entry.resting ? "Resting" : "Watching")
    }

    var body: some View {
        Group {
            if let world = entry.world {
                let small = family == .systemSmall
                let layout = small ? AnyLayout(VStackLayout(spacing: 4)) : AnyLayout(HStackLayout(spacing: accessory ? 6 : 14))
                layout {
                    plate(world, size: accessory ? 38 : small ? 58 : 104)
                    VStack(alignment: small ? .center : .leading, spacing: accessory ? 0 : 4) {
                        if !world.hour.isEmpty && world.sound != 0 && !accessory {
                            Text(world.hour).font(.caption2.smallCaps()).foregroundStyle(.secondary)
                        }
                        Text(world.companion.name).font(.system(accessory ? .caption : .headline, design: .serif).italic())
                            .lineLimit(1).minimumScaleFactor(0.55)
                        Text(world.news).font(accessory ? .caption2 : .caption)
                            .lineLimit(2).minimumScaleFactor(0.7)
                    }.multilineTextAlignment(small ? .center : .leading)
                }
                .privacySensitive()
            } else {
                VStack(spacing: 3) {
                    Image(systemName: "square.3.layers.3d")
                    Text("Strata").font(.system(.headline, design: .serif))
                    if !accessory { Text("A quiet shore.").font(.caption) }
                }
            }
        }
        .widgetURL(entry.world?.companion.link ?? URL(string: "strata://continue"))
    }
}
