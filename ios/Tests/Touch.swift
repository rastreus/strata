import XCTest

@MainActor
final class Touch: XCTestCase {
    let app = XCUIApplication()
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
        if world.exists { print("FRAME", name, state, world.frame) }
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
