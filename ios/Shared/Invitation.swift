import Foundation

enum Invitation {
    static func url(_ number: UInt32) -> URL {
        URL(string: "https://strata.example/creature/\(number)")!
    }

    static func number(_ url: URL) -> UInt32? {
        guard let id = UInt32(url.lastPathComponent), (1...64).contains(id),
              url.absoluteString == self.url(id).absoluteString else { return nil }
        return id
    }
}
