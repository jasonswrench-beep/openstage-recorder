// SPDX-License-Identifier: Apache-2.0
//! The region on a Mac: the thin frame shown round it while it is recorded, and choosing it by dragging (story A1).
//! The Mac counterpart of `win_outline.rs` and `win_region.rs`; the pictures come from the same `region_paint.rs`
//! and the rectangle's rules from the same `region_editor.rs`, so both look and behave as on Windows.
//!
//! A Mac draws windows only from a program's main thread. While recording, that thread is busy, so the frame is
//! shown by a second copy of this program (`region-outline`, a command not listed in the help), which the recording
//! starts and ends; it ends by itself too, when the recording's copy goes away. Choosing a region is a command of
//! its own (`pick-region`), so its main thread is free and the picker runs there.
//!
//! The frame lets every click through, is left out of screen recordings (`NSWindowSharingNone`), and sits just
//! outside the region, so it is not in the video in any case.
//!
//! The picker covers the chosen display with the dimmed picture and a line of words at the top. The mouse drags a
//! new rectangle, moves it (drag inside) or changes its size (drag a handle). The keyboard does all of it too: the
//! arrow keys move it by 10 pixels (1 with Option), Shift with the arrow keys changes its size, W takes the whole
//! display, Return uses it and Escape cancels. Every change is said to VoiceOver, and the words at the top say
//! the same. The four numbers can also be typed in OpenStage Recorder's own window.
//!
//! Type-checked for Apple silicon from Windows; never run. Unproven until the owner runs it on a Mac.

use crate::region_editor::{PickOutcome, RegionEditor};
use crate::region_paint::{picker_overlay, recording_frame, Canvas};
use crate::{DisplayInfo, Outline, Region};
use objc2::rc::Retained;
use objc2::{define_class, msg_send, AllocAnyThread, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAccessibilityAnnouncementKey, NSAccessibilityAnnouncementRequestedNotification, NSAccessibilityPostNotificationWithUserInfo,
    NSAccessibilityPriorityKey, NSAccessibilityPriorityLevel, NSApplication, NSApplicationActivationPolicy, NSBackingStoreType,
    NSBeep, NSColor, NSEvent, NSEventMask, NSEventModifierFlags, NSFont, NSImage, NSImageScaling, NSImageView, NSResponder,
    NSAccessibility, NSScreenSaverWindowLevel, NSTextField, NSView, NSWindow, NSWindowCollectionBehavior, NSWindowSharingType, NSWindowStyleMask,
};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGBitmapContextCreateImage, CGColorSpace, CGDirectDisplayID, CGDisplayBounds, CGImageAlphaInfo,
    CGImageByteOrderInfo, CGMainDisplayID,
};
use objc2_foundation::{
    NSDate, NSDefaultRunLoopMode, NSDictionary, NSNumber, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString,
};
use std::cell::RefCell;
use std::io::Read;
use std::process::{Child, Command, Stdio};

/// The Mac's key codes for the keys the picker answers to.
const KEY_RETURN: u16 = 36;
const KEY_ENTER: u16 = 76;
const KEY_ESCAPE: u16 = 53;
const KEY_LEFT: u16 = 123;
const KEY_RIGHT: u16 = 124;
const KEY_DOWN: u16 = 125;
const KEY_UP: u16 = 126;
const KEY_W: u16 = 13;
/// How close, in points, the pointer must be to a handle or an edge to take hold of it (as on Windows, at 96 dots per inch).
const GRAB_POINTS: f64 = 10.0;

/// Where a display is on the whole desktop, in points with the Mac's drawing corner (bottom left of the main
/// display), and how many pixels it has to a point.
fn display_points(display: &DisplayInfo) -> (NSRect, f64) {
    let id = display.handle as CGDirectDisplayID;
    let bounds = CGDisplayBounds(id);
    let main = CGDisplayBounds(CGMainDisplayID());
    let scale = if bounds.size.width > 0.0 { display.width as f64 / bounds.size.width } else { 1.0 };
    // CoreGraphics counts down from the top of the main display; AppKit counts up from its bottom.
    let y = main.size.height - (bounds.origin.y + bounds.size.height);
    (NSRect::new(NSPoint::new(bounds.origin.x, y), NSSize::new(bounds.size.width, bounds.size.height)), scale.max(1.0))
}

/// A canvas from `region_paint.rs` as a picture AppKit can show, `scale` pixels to a point.
fn image_of(canvas: &Canvas, scale: f64) -> Option<Retained<NSImage>> {
    let (w, h) = (canvas.width as usize, canvas.height as usize);
    if w == 0 || h == 0 {
        return None;
    }
    // The canvas is 0xAARRGGBB with the colour already multiplied by how solid it is: in memory on a Mac, blue,
    // green, red, then how solid, which is what a bitmap of "premultiplied first, 32-bit little end" holds.
    let mut bytes: Vec<u8> = Vec::with_capacity(w * h * 4);
    for p in &canvas.pixels {
        bytes.extend_from_slice(&p.to_le_bytes());
    }
    let space = CGColorSpace::new_device_rgb()?;
    let info = CGImageAlphaInfo::PremultipliedFirst.0 | CGImageByteOrderInfo::Order32Little.0;
    let context = unsafe { CGBitmapContextCreate(bytes.as_mut_ptr().cast(), w, h, 8, w * 4, Some(&space), info) }?;
    let picture = CGBitmapContextCreateImage(Some(&context))?;
    let size = NSSize::new(w as f64 / scale, h as f64 / scale);
    Some(NSImage::initWithCGImage_size(NSImage::alloc(), &picture, size))
}

/// The program, as a Mac app with no Dock icon and no menu bar of its own.
fn application(mtm: MainThreadMarker) -> Retained<NSApplication> {
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    app.finishLaunching();
    app
}

/// A window with no frame of its own, above everything, on every Space, at `rect` (points, AppKit's corner).
fn overlay_window(mtm: MainThreadMarker, rect: NSRect, window: Retained<NSWindow>) -> Retained<NSWindow> {
    let _ = mtm;
    window.setFrame_display(rect, false);
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    window.setHasShadow(false);
    window.setLevel(NSScreenSaverWindowLevel);
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    unsafe { window.setReleasedWhenClosed(false) };
    window
}

fn plain_window(mtm: MainThreadMarker, rect: NSRect) -> Retained<NSWindow> {
    unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            rect,
            NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        )
    }
}

// ---- the frame while recording ----

/// The second copy of this program that shows the frame. Dropping this ends it, and the frame goes.
struct FrameProcess(Child);

impl Drop for FrameProcess {
    fn drop(&mut self) {
        // Closing its input tells it to end; ending it outright is the fall-back.
        drop(self.0.stdin.take());
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Show the frame round `region` of `display` by starting `region-outline`. `None` when there is nothing to show
/// (the region is the whole display) or the frame cannot be shown; the recording goes on either way.
pub(crate) fn show_outline(display: &DisplayInfo, region: &Region) -> Option<Outline> {
    recording_frame(region, display.width, display.height, 1)?;
    let program = std::env::current_exe().ok()?;
    let child = Command::new(program)
        .arg("region-outline")
        .arg("--display")
        .arg(display.number.to_string())
        .arg("--region")
        .arg(crate::pick::region_numbers(region))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    Some(Box::new(FrameProcess(child)))
}

/// The `region-outline` command: show the frame round `region` of `display` until this program's input is closed
/// (the recording's copy ended or went away). Runs on the main thread.
pub fn run_region_outline(display: &DisplayInfo, region: &Region) -> Result<(), String> {
    let mtm = MainThreadMarker::new().ok_or("The frame round the region must be shown from the main thread.")?;
    let (screen, scale) = display_points(display);
    let pixels_per_point = scale.round().max(1.0) as i32;
    let Some(canvas) = recording_frame(region, display.width, display.height, pixels_per_point) else {
        return Ok(());
    };
    let image = image_of(&canvas, scale).ok_or("The Mac would not make the picture of the frame.")?;
    let app = application(mtm);
    // The canvas's corner is counted from the display's top left, in pixels.
    let rect = NSRect::new(
        NSPoint::new(
            screen.origin.x + canvas.left as f64 / scale,
            screen.origin.y + screen.size.height - (canvas.top as f64 + canvas.height as f64) / scale,
        ),
        NSSize::new(canvas.width as f64 / scale, canvas.height as f64 / scale),
    );
    let window = overlay_window(mtm, rect, plain_window(mtm, rect));
    window.setIgnoresMouseEvents(true);
    window.setSharingType(NSWindowSharingType::None);
    let view = NSImageView::imageViewWithImage(&image, mtm);
    view.setImageScaling(NSImageScaling::ScaleAxesIndependently);
    window.setContentView(Some(&view));
    window.orderFrontRegardless();

    // A thread waits for the input to close and then wakes the main thread, which ends.
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    std::thread::spawn(move || {
        let mut sink = [0u8; 64];
        let mut input = std::io::stdin();
        while matches!(input.read(&mut sink), Ok(n) if n > 0) {}
        let _ = tx.send(());
    });
    loop {
        let until = NSDate::dateWithTimeIntervalSinceNow(0.25);
        let event = unsafe {
            app.nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(&until), NSDefaultRunLoopMode, true)
        };
        if let Some(event) = event {
            app.sendEvent(&event);
        }
        if rx.try_recv().is_ok() {
            break;
        }
    }
    window.orderOut(None);
    Ok(())
}

// ---- choosing a region ----

struct Picking {
    editor: RegionEditor,
    number: u32,
    /// Pixels to a point on this display.
    scale: f64,
    /// The height of the display, in points (mouse positions count up from its bottom).
    height_points: f64,
    words: Option<Retained<NSTextField>>,
    done: Option<PickOutcome>,
}

const HELP: &str = "Drag to choose, or use the arrow keys to move it (Option for 1 pixel) and Shift with the arrow keys to change its size. W takes the whole display. Return uses it, Escape cancels.";

define_class!(
    /// The window of the picker: one with no frame that may still take the keyboard.
    #[unsafe(super(NSWindow, NSResponder, objc2_foundation::NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "OpenStageCaptureRegionPickerWindow"]
    struct PickerWindow;

    impl PickerWindow {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key(&self) -> bool {
            true
        }
        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main(&self) -> bool {
            true
        }
    }
);

define_class!(
    /// The dimmed display with the rectangle on it. It takes the mouse and the keyboard.
    #[unsafe(super(NSImageView, objc2_app_kit::NSControl, NSView, NSResponder, objc2_foundation::NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "OpenStageCaptureRegionPickerView"]
    #[ivars = RefCell<Picking>]
    struct PickerView;

    unsafe impl NSObjectProtocol for PickerView {}

    impl PickerView {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            true
        }
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }
        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            let (x, y, grab) = self.pixels_at(event);
            self.ivars().borrow_mut().editor.press(x, y, grab);
            self.redraw(None);
        }
        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, event: &NSEvent) {
            let (x, y, _) = self.pixels_at(event);
            self.ivars().borrow_mut().editor.drag_to(x, y);
            self.redraw(None);
        }
        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, event: &NSEvent) {
            let (x, y, _) = self.pixels_at(event);
            {
                let mut p = self.ivars().borrow_mut();
                p.editor.drag_to(x, y);
                p.editor.release();
            }
            let said = self.ivars().borrow().editor.describe_short();
            self.redraw(Some(said));
        }
        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            self.key(event);
        }
        #[unsafe(method(cancelOperation:))]
        fn cancel_operation(&self, _sender: Option<&objc2::runtime::AnyObject>) {
            self.ivars().borrow_mut().done = Some(PickOutcome::Cancelled);
        }
    }
);

impl PickerView {
    /// Where the pointer is, in pixels from the display's top left, and how near counts as on a handle.
    fn pixels_at(&self, event: &NSEvent) -> (i32, i32, i32) {
        let at = event.locationInWindow();
        let p = self.ivars().borrow();
        let x = (at.x * p.scale).round() as i32;
        let y = ((p.height_points - at.y) * p.scale).round() as i32;
        (x, y, (GRAB_POINTS * p.scale).round() as i32)
    }

    fn key(&self, event: &NSEvent) {
        let flags = event.modifierFlags();
        let shift = flags.contains(NSEventModifierFlags::Shift);
        let step = if flags.contains(NSEventModifierFlags::Option) { 1 } else { 10 };
        let arrow = match event.keyCode() {
            KEY_LEFT => Some((-step, 0)),
            KEY_RIGHT => Some((step, 0)),
            KEY_UP => Some((0, -step)),
            KEY_DOWN => Some((0, step)),
            _ => None,
        };
        if let Some((dx, dy)) = arrow {
            {
                let mut p = self.ivars().borrow_mut();
                if shift {
                    p.editor.grow(dx, dy);
                } else {
                    p.editor.nudge(dx, dy);
                }
            }
            let said = self.ivars().borrow().editor.describe_short();
            self.redraw(Some(said));
            return;
        }
        match event.keyCode() {
            KEY_RETURN | KEY_ENTER => {
                let accepted = self.ivars().borrow().editor.accepted();
                match accepted {
                    Ok((region, notes)) => self.ivars().borrow_mut().done = Some(PickOutcome::Chosen { region, notes }),
                    Err(message) => {
                        NSBeep();
                        self.redraw(Some(message));
                    }
                }
            }
            KEY_ESCAPE => self.ivars().borrow_mut().done = Some(PickOutcome::Cancelled),
            KEY_W => {
                self.ivars().borrow_mut().editor.use_whole_display();
                let said = self.ivars().borrow().editor.describe_short();
                self.redraw(Some(said));
            }
            _ => NSBeep(),
        }
    }

    /// Draw the picture again, put the rectangle in the words at the top, and say `said` to VoiceOver.
    fn redraw(&self, said: Option<String>) {
        let (canvas, scale, sentence, words) = {
            let p = self.ivars().borrow();
            let pixels_per_point = p.scale.round().max(1.0) as i32;
            (picker_overlay(&p.editor, pixels_per_point), p.scale, p.editor.describe(p.number), p.words.clone())
        };
        if let Some(image) = image_of(&canvas, scale) {
            self.setImage(Some(&image));
        }
        let line = format!("{sentence} {HELP}");
        if let Some(words) = words {
            words.setStringValue(&NSString::from_str(&line));
        }
        self.setAccessibilityLabel(Some(&NSString::from_str(&sentence)));
        if let Some(said) = said {
            announce(self, &said);
        }
    }
}

/// Ask VoiceOver to say `words` now.
fn announce(view: &NSView, words: &str) {
    let text = NSString::from_str(words);
    let priority = NSNumber::new_isize(NSAccessibilityPriorityLevel::High.0);
    unsafe {
        let info: Retained<NSDictionary<NSString, objc2::runtime::AnyObject>> = NSDictionary::from_retained_objects(
            &[NSAccessibilityAnnouncementKey, NSAccessibilityPriorityKey],
            &[Retained::into_super(Retained::into_super(text)), Retained::into_super(Retained::into_super(Retained::into_super(priority)))],
        );
        NSAccessibilityPostNotificationWithUserInfo(view, NSAccessibilityAnnouncementRequestedNotification, Some(&info));
    }
}

/// Let the author choose a rectangle of `display` (which is Display `number`), starting from `initial`. Returns when
/// the author uses it or cancels. Runs on the main thread (the `pick-region` command's).
pub fn pick_region(display: &DisplayInfo, number: u32, initial: Option<Region>) -> Result<PickOutcome, String> {
    let mtm = MainThreadMarker::new().ok_or("The picker must be shown from the main thread.")?;
    let (screen, scale) = display_points(display);
    let app = application(mtm);
    let editor = RegionEditor::new(display.width, display.height, initial);

    let window: Retained<PickerWindow> = unsafe {
        msg_send![
            PickerWindow::alloc(mtm),
            initWithContentRect: screen,
            styleMask: NSWindowStyleMask::Borderless,
            backing: NSBackingStoreType::Buffered,
            defer: false
        ]
    };
    let window = overlay_window(mtm, screen, Retained::into_super(window));
    window.setTitle(&NSString::from_str(&format!("Choose the part of Display {number} to record")));

    let picking = Picking { editor, number, scale, height_points: screen.size.height, words: None, done: None };
    let view: Retained<PickerView> = unsafe { msg_send![super(PickerView::alloc(mtm).set_ivars(RefCell::new(picking))), init] };
    view.setImageScaling(NSImageScaling::ScaleAxesIndependently);
    view.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), screen.size));

    // The words at the top of the display, on a dark band so they can be read on any screen.
    let words = NSTextField::labelWithString(&NSString::from_str(HELP), mtm);
    words.setTextColor(Some(&NSColor::whiteColor()));
    words.setBackgroundColor(Some(&NSColor::colorWithWhite_alpha(0.0, 0.85)));
    words.setDrawsBackground(true);
    words.setFont(Some(&NSFont::systemFontOfSize(16.0)));
    words.setAlignment(objc2_app_kit::NSTextAlignment::Center);
    let band = 64.0_f64.min(screen.size.height / 4.0);
    words.setFrame(NSRect::new(NSPoint::new(0.0, screen.size.height - band), NSSize::new(screen.size.width, band)));
    view.addSubview(&words);
    view.ivars().borrow_mut().words = Some(words);

    window.setContentView(Some(&view));
    let start = view.ivars().borrow().editor.describe(number);
    view.redraw(None);
    #[allow(deprecated)]
    app.activateIgnoringOtherApps(true);
    window.makeKeyAndOrderFront(None);
    window.makeFirstResponder(Some(&view));
    announce(&view, &format!("Choose the part of Display {number} to record. {start} {HELP}"));

    let outcome = loop {
        if let Some(done) = view.ivars().borrow_mut().done.take() {
            break done;
        }
        let until = NSDate::distantFuture();
        let event = unsafe {
            app.nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(&until), NSDefaultRunLoopMode, true)
        };
        if let Some(event) = event {
            app.sendEvent(&event);
        }
    };
    window.orderOut(None);
    Ok(outcome)
}
