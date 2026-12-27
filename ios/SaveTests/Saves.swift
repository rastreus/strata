import XCTest

/// Saving and going on in the app, by touch. ios/saves-app.sh runs these in order
/// and compares what they leave on the disk with the other shells.
@MainActor
final class Saves: XCTestCase {
    let app = XCUIApplication()
    var world: XCUIElement { app.descendants(matching: .any)["World"] }
    /// Where she stands and which way she looks.
    var place: [Int] {
        let values = (world.value as? String ?? "").split(separator: ",").compactMap { Int($0) }
        XCTAssertEqual(values.count, 7)
        return values.count == 7 ? Array(values[3...5]) : []
    }
    var talking: Bool { (world.value as? String ?? "").split(separator: ",")[1] == "1" }

    override func setUp() { continueAfterFailure = false }

    func start(_ arguments: String...) {
        // The seed that blood/play/interchange.c begins on.
        app.launchArguments = ["-replay", "-seed", "583384", "-still", "YES"] + arguments
        app.launch()
    }
    /// As waitForExistence, which lets a second go by before it first looks.
    func until(_ what: String, _ holds: () -> Bool) {
        let end = Date.now + 10
        while !holds() {
            if Date.now > end { return XCTFail(what) }
            RunLoop.current.run(until: .now + 0.05)
        }
    }
    func tap(_ name: String) {
        let button = app.buttons[name]
        until(name) { button.exists }
        button.tap()
    }
    func goOn() {
        tap("Continue")
        until("the world") { world.exists }
    }
    func capture(_ name: String) {
        let shot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        shot.name = name
        shot.lifetime = .keepAlways
        add(shot)
        print("FRAME", name)
    }

    func test1Save() {
        start("-fresh")
        until("Begin") { app.buttons["Begin"].exists }
        XCTAssertFalse(app.buttons["Continue"].exists)
        capture("01-new")
        tap("Begin")
        until("the world") { world.exists }
        for _ in 0..<40 { if !talking { break }; tap("A") }
        tap("Up"); tap("Right"); tap("Up")
        let stood = place
        capture("02-before")
        tap("Menu")
        tap("Save")
        XCTAssertEqual(app.staticTexts["Notice"].label, "Saved.")
        capture("03-saved")
        app.terminate()

        start()
        until("Continue") { app.buttons["Continue"].exists }
        capture("04-continue")
        goOn()
        // Her heading is the shell's and is in no save. She looks north again.
        XCTAssertEqual(stood[2], 90)
        XCTAssertEqual(place, [stood[0], stood[1], 0])
        capture("05-after")
        app.terminate()
    }

    /// Nothing is asked for. The app is left, and then ended.
    func test2Leave() {
        start()
        goOn()
        tap("Up")
        let stood = place
        capture("06-before")
        let seen = world.screenshot().pngRepresentation
        XCUIDevice.shared.press(.home)
        until("the background") { app.state == .runningBackground || app.state == .runningBackgroundSuspended }
        app.terminate()
        start()
        goOn()
        XCTAssertEqual(place, stood)
        XCTAssertEqual(world.screenshot().pngRepresentation, seen, "another picture after Continue")
        capture("07-after")
        app.terminate()
    }

    /// The app dies within the save. The last leaves the gap between two renames.
    func test3Cut() {
        let cuts: [(String, Bool, Bool)] = [("W2", false, false), ("W4", false, false),
                                            ("W8", true, true), ("W7", true, false)]
        var back = true
        for (cut, refuse, published) in cuts {
            if refuse { start("-cut", cut, "-refuse") } else { start("-cut", cut) }
            goOn()
            let before = place
            tap(back ? "Down" : "Up")
            let after = place
            XCTAssertNotEqual(before, after)
            tap("Menu")
            tap("Save")
            until("no death at " + cut) { app.state == .notRunning }
            if cut == "W7" { break }
            start()
            goOn()
            XCTAssertEqual(place, published ? after : before, cut)
            app.terminate()
            if published { back.toggle() }
            print("CUT", cut, before, after, published)
        }
    }

    /// After two more deaths in the repair, which the script sees to.
    func test4Repaired() {
        start()
        goOn()
        capture("08-repaired")
        tap("Menu")
        tap("Save")
        XCTAssertEqual(app.staticTexts["Notice"].label, "Saved.")
        app.terminate()
    }
}
