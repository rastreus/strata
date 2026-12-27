import WidgetKit
import SwiftUI

@main struct Companion: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: World.kind, provider: Almanac()) { moment in
            Page(moment: moment)
        }
        .configurationDisplayName("A companion")
        .description("A familiar face and the last sound from your journey.")
        .supportedFamilies([.systemSmall, .systemMedium, .accessoryRectangular])
    }
}

private struct Page: View {
    @Environment(\.widgetFamily) var family
    let moment: Moment
    var body: some View {
        AlmanacView(entry: moment, family: family)
            .containerBackground(.background, for: .widget)
    }
}

#Preview(as: .systemSmall) { Companion() } timeline: {
    Almanac().moments(at: .now, world: World.read())[0]
}
#Preview(as: .systemMedium) { Companion() } timeline: {
    Almanac().moments(at: .now, world: World.read())[1]
}
#Preview(as: .accessoryRectangular) { Companion() } timeline: {
    Almanac().moments(at: .now, world: World.read())[2]
}
