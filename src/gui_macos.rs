//! Native macOS application menu bar integration.
//!
//! A macOS application is expected to expose its commands through the system
//! menu bar (next to the Apple menu).  egui draws only inside the window, so
//! this module installs real `NSMenu` items whose action callbacks record a
//! command id that the GUI loop polls and dispatches.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use objc2::runtime::{AnyObject, NSObject};
use objc2::{define_class, msg_send, sel, ClassType};
use objc2_app_kit::{
    NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication,
    NSEventModifierFlags, NSMenu, NSMenuItem,
};
use objc2_foundation::{MainThreadMarker, NSInteger, NSString};

pub const CMD_NEW: usize = 1;
pub const CMD_OPEN: usize = 2;
pub const CMD_SAVE: usize = 3;
pub const CMD_SAVE_ALL: usize = 4;
pub const CMD_CLOSE: usize = 5;
pub const CMD_PRINT: usize = 6;
pub const CMD_UNDO: usize = 7;
pub const CMD_REDO: usize = 8;
pub const CMD_FIND: usize = 9;
pub const CMD_REPLACE: usize = 10;
pub const CMD_FULLSCREEN: usize = 11;
pub const CMD_SETTINGS: usize = 12;
pub const CMD_PLUGINS: usize = 13;
pub const CMD_ABOUT: usize = 14;
pub const CMD_TOGGLE_THEME: usize = 15;
pub const CMD_SPLIT: usize = 16;

static PENDING: AtomicUsize = AtomicUsize::new(0);
static INSTALLED: AtomicBool = AtomicBool::new(false);

thread_local! {
    static TARGET: RefCell<Option<objc2::rc::Retained<MenuTarget>>> = const { RefCell::new(None) };
}

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "RNotepadMenuTarget"]
    struct MenuTarget;

    impl MenuTarget {
        #[unsafe(method(activate:))]
        fn activate(&self, sender: *mut AnyObject) {
            let tag: NSInteger = unsafe { msg_send![sender, tag] };
            PENDING.store(tag as usize, Ordering::SeqCst);
        }
    }
);

fn add_item(
    menu: &NSMenu,
    mtm: MainThreadMarker,
    target: &MenuTarget,
    title: &str,
    command: Option<usize>,
    key: &str,
    mask: NSEventModifierFlags,
) {
    let item = NSMenuItem::new(mtm);
    item.setTitle(&NSString::from_str(title));
    if let Some(command) = command {
        unsafe {
            item.setTarget(Some(target));
            item.setAction(Some(sel!(activate:)));
        }
        item.setTag(command as NSInteger);
    }
    if !key.is_empty() {
        item.setKeyEquivalent(&NSString::from_str(key));
        item.setKeyEquivalentModifierMask(mask);
    }
    menu.addItem(&item);
}

fn add_submenu(main: &NSMenu, mtm: MainThreadMarker, title: &str, build: impl FnOnce(&NSMenu)) {
    let item = NSMenuItem::new(mtm);
    item.setTitle(&NSString::from_str(title));
    let submenu = NSMenu::new(mtm);
    build(&submenu);
    item.setSubmenu(Some(&submenu));
    main.addItem(&item);
}

/// Install the native main menu. Must be called on the main thread.
pub fn install() {
    if INSTALLED.swap(true, Ordering::SeqCst) {
        return;
    }
    let Some(mtm) = MainThreadMarker::new() else {
        INSTALLED.store(false, Ordering::SeqCst);
        return;
    };
    let app = NSApplication::sharedApplication(mtm);
    let target: objc2::rc::Retained<MenuTarget> = unsafe { msg_send![MenuTarget::class(), new] };
    TARGET.with(|slot| slot.replace(Some(target.clone())));

    let main = NSMenu::new(mtm);
    let cmd = NSEventModifierFlags::Command;

    // Application menu.
    add_submenu(&main, mtm, "Rnotepad ++", |menu| {
        add_item(
            menu,
            mtm,
            &target,
            "About Rnotepad ++",
            Some(CMD_ABOUT),
            "",
            NSEventModifierFlags::empty(),
        );
        add_item(
            menu,
            mtm,
            &target,
            "Toggle Dark Mode",
            Some(CMD_TOGGLE_THEME),
            "",
            NSEventModifierFlags::empty(),
        );
    });
    add_submenu(&main, mtm, "File", |menu| {
        add_item(menu, mtm, &target, "New", Some(CMD_NEW), "n", cmd);
        add_item(menu, mtm, &target, "Open…", Some(CMD_OPEN), "o", cmd);
        add_item(menu, mtm, &target, "Save", Some(CMD_SAVE), "s", cmd);
        add_item(
            menu,
            mtm,
            &target,
            "Save All",
            Some(CMD_SAVE_ALL),
            "s",
            cmd | NSEventModifierFlags::Shift,
        );
        add_item(menu, mtm, &target, "Close", Some(CMD_CLOSE), "w", cmd);
        add_item(menu, mtm, &target, "Print…", Some(CMD_PRINT), "p", cmd);
    });
    add_submenu(&main, mtm, "Edit", |menu| {
        add_item(menu, mtm, &target, "Undo", Some(CMD_UNDO), "z", cmd);
        add_item(
            menu,
            mtm,
            &target,
            "Redo",
            Some(CMD_REDO),
            "z",
            cmd | NSEventModifierFlags::Shift,
        );
        add_item(menu, mtm, &target, "Find…", Some(CMD_FIND), "f", cmd);
        add_item(menu, mtm, &target, "Replace…", Some(CMD_REPLACE), "h", cmd);
    });
    add_submenu(&main, mtm, "View", |menu| {
        add_item(
            menu,
            mtm,
            &target,
            "Toggle Full Screen",
            Some(CMD_FULLSCREEN),
            "f",
            cmd | NSEventModifierFlags::Control,
        );
        add_item(
            menu,
            mtm,
            &target,
            "Split View",
            Some(CMD_SPLIT),
            "",
            NSEventModifierFlags::empty(),
        );
        add_item(
            menu,
            mtm,
            &target,
            "Settings…",
            Some(CMD_SETTINGS),
            ",",
            cmd,
        );
    });
    add_submenu(&main, mtm, "Plugins", |menu| {
        add_item(
            menu,
            mtm,
            &target,
            "Plugin Manager…",
            Some(CMD_PLUGINS),
            "",
            NSEventModifierFlags::empty(),
        );
    });
    app.setMainMenu(Some(&main));

    let quit_item = NSMenuItem::new(mtm);
    quit_item.setTitle(&NSString::from_str("Quit Rnotepad ++"));
    quit_item.setKeyEquivalent(&NSString::from_str("q"));
    quit_item.setKeyEquivalentModifierMask(cmd);
    unsafe {
        quit_item.setAction(Some(sel!(terminate:)));
        quit_item.setTarget(None);
    }
    if let Some(app_menu) = main.itemAtIndex(0).and_then(|item| item.submenu()) {
        app_menu.addItem(&quit_item);
    }
    app.activateIgnoringOtherApps(true);
}

/// Return the most recent native menu command, if any.
pub fn poll() -> Option<usize> {
    let value = PENDING.swap(0, Ordering::SeqCst);
    (value != 0).then_some(value)
}

/// Keep the native window chrome in sync with the in-app theme.
pub fn sync_appearance(dark: bool) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let name = if dark {
        unsafe { NSAppearanceNameDarkAqua }
    } else {
        unsafe { NSAppearanceNameAqua }
    };
    let appearance = NSAppearance::appearanceNamed(name);
    let app = NSApplication::sharedApplication(mtm);
    app.setAppearance(appearance.as_deref());
}
