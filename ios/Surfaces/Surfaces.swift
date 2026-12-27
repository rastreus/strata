import XCTest

// The built extension where the system draws it, on a simulator made for the run. The lane puts
// the web's late journey on its disk first, so the hour and the discoveries are known.
@MainActor
final class Surfaces: XCTestCase {
    let app = XCUIApplication()
    let board = XCUIApplication(bundleIdentifier: "com.apple.springboard")
    var widgets: XCUIElementQuery {
        board.icons.matching(NSPredicate(format: "label == 'Strata' AND value CONTAINS 'Widget'"))
    }

    func capture(_ name: String) {
        let shot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        shot.name = name
        shot.lifetime = .keepAlways
        add(shot)
    }

    func tap(_ item: XCUIElement, _ line: UInt = #line) {
        XCTAssertTrue(item.waitForExistence(timeout: 10), line: line)
        item.tap()
    }

    override func setUp() async throws {
        continueAfterFailure = false
        app.launch()
        tap(app.buttons["Continue"])
        XCTAssertTrue(app.descendants(matching: .any)["World"].waitForExistence(timeout: 10))
        XCUIDevice.shared.press(.home)
        sleep(1)
    }

    func edit(_ item: String) {
        if !board.buttons["Edit"].exists {
            board.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.7)).press(forDuration: 1.5)
        }
        tap(board.buttons["Edit"])
        tap(board.buttons[item])
    }

    /// The share of dark pixels in the middle of the companion's plate, which is the white at the
    /// left of the medium widget. A plate that has lost its drawing has none.
    func ink(_ widget: XCUIElement) -> Double {
        let image = widget.screenshot().image.cgImage!
        let w = image.width, h = image.height
        var pixels = [UInt8](repeating: 0, count: w * h)
        CGContext(data: &pixels, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w,
                  space: CGColorSpaceCreateDeviceGray(), bitmapInfo: 0)!
            .draw(image, in: CGRect(x: 0, y: 0, width: w, height: h))
        var left = w, right = 0, top = h, bottom = 0
        for y in 0..<h {
            for x in 0..<(w * 45 / 100) where pixels[y * w + x] > 245 {
                left = min(left, x); right = max(right, x); top = min(top, y); bottom = max(bottom, y)
            }
        }
        let wide = right - left, high = bottom - top
        XCTAssertTrue(wide > 100 && high > 100)
        var dark = 0, all = 0
        for y in (top + high * 3 / 10)..<(top + high * 7 / 10) {
            for x in (left + wide * 3 / 10)..<(left + wide * 7 / 10) {
                all += 1
                if pixels[y * w + x] < 60 { dark += 1 }
            }
        }
        return Double(dark) / Double(all)
    }

    func testHome() {
        for page in 0...1 {
            edit("Add Widget")
            let find = board.searchFields["Search Widgets"]
            tap(find)
            find.typeText("Strata")
            tap(board.collectionViews["add-sheet-collection-view"].cells["Strata"])
            let add = board.buttons.matching(NSPredicate(format: "label CONTAINS 'Add Widget'")).firstMatch
            XCTAssertTrue(add.waitForExistence(timeout: 10))
            sleep(1)
            if page == 1 { board.swipeLeft(); sleep(1) }
            add.tap()
            sleep(2)
        }
        tap(board.buttons["Done"])
        sleep(1)
        XCTAssertEqual(widgets.count, 2)
        let medium = widgets.allElementsBoundByIndex.max { $0.frame.width < $1.frame.width }!
        XCTAssertTrue(medium.frame.width > medium.frame.height * 1.5)
        capture("home")
        edit("Customize")
        for look in ["Clear", "Tinted"] {
            tap(board.buttons[look])
            sleep(3)
            capture("home-\(look.lowercased())")
            let share = ink(medium)
            print("INK", look, share)
            XCTAssertGreaterThan(share, 0.1, look)
        }
        XCUIDevice.shared.press(.home)
        sleep(1)
        if !medium.isHittable { board.swipeLeft(); sleep(1) }
        medium.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.4)).tap()
        XCTAssertTrue(app.navigationBars["№ 001"].waitForExistence(timeout: 10))
        capture("home-tapped")
    }

    func testLock() {
        XCUIDevice.shared.perform(NSSelectorFromString("pressLockButton"))
        sleep(2)
        XCUIDevice.shared.press(.home)
        sleep(1)
        board.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).press(forDuration: 1.5)
        tap(board.buttons["Customize"].firstMatch)
        tap(board.buttons["grouped-widgets-reticle-view"].firstMatch)
        sleep(2)
        board.swipeUp()
        tap(board.cells["Strata"].firstMatch)
        sleep(2)
        board.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.77)).tap()
        sleep(2)
        capture("lock")
    }

    func testSpotlight() {
        let spot = XCUIApplication(bundleIdentifier: "com.apple.Spotlight")
        func found(_ name: String) -> XCUIElement {
            spot.cells.matching(NSPredicate(format: "label CONTAINS %@", name + ", Strata · Bestiary")).firstMatch
        }
        board.swipeDown()
        sleep(2)
        if spot.buttons["Continue"].exists { spot.buttons["Continue"].tap() }
        // The index is the system's, and a new simulator's takes its time.
        let clear = String(repeating: XCUIKeyboardKey.delete.rawValue, count: 11)
        var tries = 1
        spot.typeText("Mola Strata")
        while !found("Mola Strata").waitForExistence(timeout: 5) && tries < 16 {
            tries += 1
            spot.typeText(clear + "Mola Strata")
        }
        print("SPOTLIGHT tries", tries)
        XCTAssertTrue(found("Mola Strata").exists)
        capture("spotlight")
        // The lane checks that the journey has not met this one.
        spot.typeText(clear + "Nidus Lonsdaleite")
        sleep(4)
        capture("spotlight-unmet")
        XCTAssertFalse(found("Nidus Lonsdaleite").exists)
    }
}
