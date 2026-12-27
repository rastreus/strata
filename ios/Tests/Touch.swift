import XCTest

@MainActor
final class Touch: XCTestCase {
    let app = XCUIApplication()
    /// Where the picture was first put. It never leaves, whatever is over it.
    var placed: CGRect?
    var world: XCUIElement { app.descendants(matching: .any)["World"] }
    var state: [Int] {
        let values = (world.value as? String ?? "").split(separator: ",").compactMap { Int($0) }
        XCTAssertEqual(values.count, 7)
        return values.count == 7 ? values : Array(repeating: -1, count: 7)
    }

    func tap(_ name: String) {
        let button = app.buttons[name]
        XCTAssertTrue(button.isHittable)
        button.tap()
    }

    func capture(_ name: String) {
        let shot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        shot.name = name
        shot.lifetime = .keepAlways
        add(shot)
        guard world.exists else { return }
        print("FRAME", name, state, world.frame)
        if placed == nil { placed = world.frame }
        XCTAssertEqual(world.frame, placed, "the picture moved at " + name)
    }

    /// Longer than a held button waits before it speaks again, and than a turn takes.
    func settle() { Thread.sleep(forTimeInterval: 0.6) }

    /// From an empty disk, through the opening, to the shore.
    func land() {
        continueAfterFailure = false
        app.launchArguments = ["-replay", "-fresh"]
        app.launch()
        XCTAssertTrue(app.buttons["Begin"].waitForExistence(timeout: 10))
        XCTAssertFalse(app.buttons["Continue"].exists)
        tap("Begin")
        XCTAssertTrue(world.waitForExistence(timeout: 10))
        for _ in 0..<24 {
            if state[1] == 0 { break }
            tap("A")
        }
        XCTAssertEqual(Array(state.prefix(6)), [1,0,11,5,17,0])
    }

    func still(_ on: Bool) {
        tap("Settings")
        let toggle = app.switches["Still"].switches.firstMatch
        XCTAssertTrue(toggle.waitForExistence(timeout: 5))
        if (toggle.value as? String == "1") != on { toggle.tap() }
        XCTAssertEqual(toggle.value as? String, on ? "1" : "0")
        tap("Done")
        XCTAssertTrue(app.buttons["Down"].wait(for: \.isHittable, toEqual: true, timeout: 5))
    }

    /// Everything a hand needs is on the one upright screen, apart from everything else.
    func layout() {
        let screen = app.windows.firstMatch.frame
        let picture = world.frame
        let chrome = ["Menu", "Bestiary", "Settings"].map { ($0, app.buttons[$0].frame) }
        let deck = ["Up", "Down", "Left", "Right", "A", "B"].map { ($0, app.buttons[$0].frame) }
        let scale = XCUIScreen.main.screenshot().image.scale
        let factor = picture.width * scale / 400
        print("LAYOUT screen", screen, "at", scale, "picture", picture, "factor", factor,
              "margins", picture.minX, picture.minY, screen.maxY - picture.maxY)
        XCTAssertLessThan(screen.width, screen.height)
        XCTAssertEqual(factor, factor.rounded(), accuracy: 0.001)
        XCTAssertEqual(picture.height * scale, 240 * factor, accuracy: 0.01)
        XCTAssertEqual(picture.midX, screen.midX, accuracy: 0.5)
        XCTAssertGreaterThan(400 * (factor + 1), screen.width * scale, "a larger whole step fits")
        for (name, frame) in chrome + deck {
            print("LAYOUT", name, frame)
            XCTAssertTrue(app.buttons[name].isHittable, name)
            XCTAssertGreaterThanOrEqual(min(frame.width, frame.height), 44, name)
            // Clear of the island and of the home indicator on both phones.
            XCTAssertTrue(screen.inset(by: UIEdgeInsets(top: 59, left: 0, bottom: 34, right: 0)).contains(frame), name)
        }
        for (name, frame) in chrome { XCTAssertLessThan(frame.maxY, picture.minY, name) }
        for (name, frame) in deck { XCTAssertGreaterThan(frame.minY, max(picture.maxY, screen.midY), name) }
        let all = chrome + deck
        for i in all.indices {
            for j in all.indices.dropFirst(i + 1) {
                XCTAssertFalse(all[i].1.insetBy(dx: 0.5, dy: 0.5).intersects(all[j].1), all[i].0 + " over " + all[j].0)
            }
        }
    }

    /// Held, dragged off, and taken away by the system. South of the landing there is only
    /// water, so each step that is heard is counted and none is taken.
    func testHolds() {
        land()
        layout()
        capture("25-layout")
        XCUIDevice.shared.orientation = .landscapeLeft
        sleep(1)
        layout()
        capture("26-sideways")
        XCUIDevice.shared.orientation = .portrait
        sleep(1)

        func heard(_ what: String, _ does: () -> Void) -> Int {
            let before = state
            does()
            if app.state != .runningForeground { app.activate() }
            XCTAssertTrue(world.waitForExistence(timeout: 5))
            let after = state
            settle()
            XCTAssertEqual(state, after, what + " went on after the finger left")
            XCTAssertEqual([after[0], after[3], after[4]], [1,5,17], what)
            print("HEARD", what, after[2] - before[2])
            return after[2] - before[2]
        }
        let down = app.buttons["Down"]
        // One at once, one after 380 ms, then one each 210 ms.
        XCTAssertTrue((4...7).contains(heard("hold") { down.press(forDuration: 1.2) }))
        XCTAssertEqual(heard("turn") { app.buttons["Left"].press(forDuration: 1.2) }, 0)
        XCTAssertEqual(state[5], 300, "a held turn is one turn")
        tap("Right")
        // Off the button and on to the next one, and the finger stays down. Neither is pressed.
        let off = heard("drag") {
            down.press(forDuration: 0.1, thenDragTo: app.buttons["B"], withVelocity: .fast, thenHoldForDuration: 1.5)
        }
        XCTAssertTrue((1...2).contains(off))
        XCTAssertEqual(state[5], 0)
        // ios/check.sh sees this line and brings another app to the front under the finger.
        print("INTERRUPT")
        var left = false
        let cut = heard("interruption") {
            down.press(forDuration: 6)
            left = app.state != .runningForeground
        }
        XCTAssertTrue(left, "nothing interrupted the hold")
        XCTAssertTrue((1...20).contains(cut), "six seconds would be 27")
        capture("27-interrupted")

        // Changed in play, Still costs nothing, and a turn comes to rest in the same place.
        for on in [false, true] {
            let before = state
            still(on)
            XCTAssertEqual(state, before)
            for (key, rest) in [("Right", 60), ("Left", 30)] {
                tap(key)
                settle()
                XCTAssertEqual(state[5], rest)
            }
            XCTAssertEqual(state[2], before[2])
            tap("Down")
            settle()
            XCTAssertEqual(state, [1,0,before[2]+1,5,17,0,0])
        }
    }

    /// Steps with looking and reading between them. ios/check.sh gives the steps alone to the
    /// web, the cartridge and the Rust, and all four saves must be the same to the byte.
    func testTrace() {
        land()
        var steps: [String] = [], buttons = ""
        var way = 0
        func step(_ key: String) {
            let before = state
            let heading = (before[5] + 45) / 90 % 4
            while way != heading { buttons += "R"; way = (way + 1) % 4 }
            tap(key)
            let after = state
            XCTAssertEqual([after[0], after[2]], [1, before[2] + 1])
            XCTAssertEqual(after[5], heading * 90, "a step squares the view")
            steps.append(["Up", "Right", "Down", "Left"][(heading + (key == "Up" ? 0 : 2)) % 4])
            buttons += key.prefix(1)
        }
        func free(_ what: String, _ does: () -> Void) {
            let before = state
            does()
            settle()
            XCTAssertEqual(Array(state[0...4]), Array(before[0...4]), what)
        }
        func drag(_ x: CGFloat, _ y: CGFloat) {
            world.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
                .press(forDuration: 0.05, thenDragTo: world.coordinate(withNormalizedOffset: CGVector(dx: x, dy: y)))
        }
        step("Up")
        free("look right") { world.swipeLeft() }
        XCTAssertNotEqual(state[5] % 90, 0)
        step("Up")
        let square = state
        free("up and down") { drag(0.5, 0.05); drag(0.5, 0.95) }
        free("a tap") { world.tap() }
        XCTAssertEqual(state, square, "only a sideways drag looks")
        free("there and back") { world.swipeRight(); world.swipeLeft() }
        free("look left") { world.swipeRight() }
        step("Down")
        tap("B")
        var pages = [world.label]
        for _ in 0..<4 { world.swipeLeft(); pages.append(world.label) }
        XCTAssertEqual(Set(pages).count, 4, "four sections and round again")
        XCTAssertEqual(pages.first, pages.last)
        world.swipeRight()
        XCTAssertEqual(world.label, pages[3])
        world.tap()
        XCTAssertEqual(world.label, pages[3])
        XCTAssertEqual(state[2], square[2] + 1, "no page is told to the game")
        tap("B")
        free("the native book") {
            tap("Bestiary")
            XCTAssertTrue(app.buttons["Sighting-1"].waitForExistence(timeout: 5))
            tap("Done")
        }
        free("the menu") { tap("Menu"); tap("Resume") }
        step("Up")
        // What is drawn is said, where VoiceOver finds it.
        XCTAssertTrue(world.label.contains("The Doorstep") && world.label.contains("HP "))
        capture("28-trace")
        tap("Menu")
        tap("Save")
        XCTAssertEqual(app.staticTexts["Notice"].label, "Saved.")
        print("STEPS", steps.joined(separator: ","), buttons)
        app.terminate()
    }

    func testJourney() {
        continueAfterFailure = false
        app.launchArguments = ["-replay"]
        app.launch()
        XCTAssertTrue(app.buttons["Begin"].waitForExistence(timeout: 10))
        capture("01-title")
        tap("Bestiary")
        XCTAssertTrue(app.staticTexts["No discoveries yet"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.searchFields.firstMatch.exists)
        capture("18-empty")
        tap("Done")
        tap("Settings")
        let haptics = app.switches["Haptics"].switches.firstMatch
        XCTAssertTrue(haptics.waitForExistence(timeout: 5))
        XCTAssertTrue(haptics.isHittable)
        capture("02-settings")
        if haptics.value as? String == "1" { haptics.tap() }
        XCTAssertEqual(haptics.value as? String, "0")
        haptics.tap()
        let still = app.switches["Still"].switches.firstMatch
        if still.value as? String != "1" { still.tap() }
        tap("Done")
        tap("Begin")
        XCTAssertTrue(world.waitForExistence(timeout: 10))
        XCTAssertEqual(state[1], 1)
        capture("03-opening")
        let opening = state
        tap("Bestiary")
        let firstCard = app.buttons["Sighting-1"]
        XCTAssertTrue(firstCard.waitForExistence(timeout: 5))
        let cards = app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH 'Sighting-'"))
        XCTAssertEqual(cards.count, 1)
        capture("19-discovered")
        firstCard.tap()
        XCTAssertTrue(app.staticTexts["Temperament"].waitForExistence(timeout: 5))
        capture("20-detail")
        app.navigationBars.buttons.firstMatch.tap()
        let search = app.searchFields.firstMatch
        search.tap()
        search.typeText("002")
        XCTAssertEqual(cards.count, 0)
        capture("21-no-results")
        search.buttons.firstMatch.tap()
        search.typeText("001")
        XCTAssertTrue(firstCard.waitForExistence(timeout: 5))
        capture("22-search")
        search.buttons.firstMatch.tap()
        search.typeText("mola")
        XCTAssertTrue(firstCard.waitForExistence(timeout: 5))
        XCTAssertEqual(cards.count, 1)
        let bar = app.navigationBars.firstMatch
        bar.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
            .press(forDuration: 0.1, thenDragTo: app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.95)))
        XCTAssertTrue(world.waitForExistence(timeout: 5))
        XCTAssertEqual(state, opening)
        tap("A")
        capture("04-advance")
        for _ in 0..<24 {
            if state[1] == 0 { break }
            tap("A")
        }
        XCTAssertEqual(Array(state.prefix(5)), [1,0,11,5,17])
        capture("05-land")
        tap("Down")
        XCTAssertEqual(Array(state[2...4]), [12,5,17])
        capture("06-blocked")
        world.swipeLeft()
        sleep(1)
        XCTAssertEqual(state[2], 12)
        XCTAssertNotEqual(state[5], 0)
        capture("07-look")
        tap("B")
        let book = world.label
        capture("08-book")
        world.swipeLeft()
        XCTAssertNotEqual(world.label, book)
        XCTAssertEqual(state[2], 12)
        capture("09-page")
        tap("B")
        XCTAssertEqual(state[0], 1)
        // Reorient from the swipe's actual release angle.
        for _ in 0..<4 {
            if (state[5]+45)/90 % 4 == 0 { break }
            tap("Right")
        }
        tap("Up")
        XCTAssertEqual(Array(state[2...5]), [13,5,16,0])
        capture("10-step")
        tap("Up")
        tap("Right")
        XCTAssertEqual(state[5], 60)
        capture("11-turn")
        for _ in 0..<4 { tap("Up") }
        tap("Left")
        tap("Up")
        XCTAssertEqual(Array(state[3...5]), [9,14,0])
        capture("12-near")
        tap("A")
        XCTAssertEqual(state[1], 1)
        capture("13-reach")
        let first = world.label
        tap("A")
        XCTAssertNotEqual(world.label, first)
        capture("14-dialogue")
        let before = state
        XCUIDevice.shared.press(.home)
        app.activate()
        sleep(1)
        XCTAssertEqual(state, before)
        capture("15-resume")
        for _ in 0..<24 {
            if state[1] == 0 { break }
            tap("A")
        }
        XCTAssertEqual(state[0], 1)
        for _ in 0..<5 { tap("Up") }
        XCTAssertEqual(state[1], 1)
        for _ in 0..<24 {
            if state[1] == 0 { break }
            tap("A")
        }
        XCTAssertTrue(world.label.contains("Fight"))
        capture("16-battle")
        let battle = state
        tap("Bestiary")
        XCTAssertTrue(firstCard.waitForExistence(timeout: 5))
        XCTAssertGreaterThan(cards.count, 1)
        capture("23-collection")
        tap("Done")
        XCTAssertEqual(state, battle)
        for _ in 0..<48 {
            if state[0] == 1 { break }
            tap("A")
        }
        XCTAssertEqual(state[0], 1)
        capture("17-return")
        tap("Menu")
        capture("24-menu")
        tap("Resume")
        XCTAssertTrue(world.waitForExistence(timeout: 5))
        XCTAssertEqual(state[0], 1)
    }
}
