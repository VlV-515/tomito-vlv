//! Menu bar icon, its clock and its menu.

use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{sel, AnyThread, MainThreadMarker};
use objc2_app_kit::{
    NSApplication, NSCellImagePosition, NSFont, NSFontWeightRegular, NSImage, NSMenu, NSMenuItem,
    NSStatusBar, NSStatusItem, NSVariableStatusItemLength,
};
use objc2_foundation::{NSData, NSSize, NSString};
use tomito_core::{clock, phase_title, text, Action, Page, Settings, Snapshot, Text};

const ICON: &[u8] = include_bytes!("../tray.png");
const ICON_SIDE: f64 = 18.0;

struct Item {
    status: Retained<NSStatusItem>,
    menu: Retained<NSMenu>,
    /// First line of the menu: the phase and its time.
    heading: Retained<NSMenuItem>,
}

thread_local! {
    static ITEM: RefCell<Option<Item>> = const { RefCell::new(None) };
}

/// What a menu item does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Act(Action),
    Show(Page),
    Quit,
}

impl Choice {
    const ALL: [Self; 7] = [
        Self::Act(Action::Toggle),
        Self::Act(Action::Skip),
        Self::Act(Action::Restart),
        Self::Show(Page::Timer),
        Self::Show(Page::Preferences),
        Self::Show(Page::About),
        Self::Quit,
    ];

    /// Number that AppKit keeps in the menu item. Zero is for items that do nothing.
    fn tag(self) -> isize {
        Self::ALL.iter().position(|c| *c == self).map_or(0, |index| index as isize + 1)
    }

    pub fn from_tag(tag: isize) -> Option<Self> {
        Self::ALL.get(usize::try_from(tag - 1).ok()?).copied()
    }
}

/// Shows the current state and language.
pub fn update(settings: &Settings, timer: &Snapshot, mtm: MainThreadMarker) {
    let item = ITEM.take().unwrap_or_else(|| create(mtm));
    fill(&item, settings, timer, mtm);
    ITEM.set(Some(item));
    tick(settings, timer, mtm);
}

/// Shows the time.
pub fn tick(settings: &Settings, timer: &Snapshot, mtm: MainThreadMarker) {
    ITEM.with_borrow(|item| {
        let Some(item) = item else { return };
        let time = clock(timer.remaining_ms.div_ceil(1000));
        let phase = phase_title(settings.language, timer.phase);
        item.heading.setTitle(&NSString::from_str(&format!("{phase}  {time}")));
        if let Some(button) = item.status.button(mtm) {
            let title = if timer.running { format!(" {time}") } else { String::new() };
            button.setTitle(&NSString::from_str(&title));
            button.setImagePosition(if timer.running {
                NSCellImagePosition::ImageLeft
            } else {
                NSCellImagePosition::ImageOnly
            });
        }
    });
}

fn create(mtm: MainThreadMarker) -> Item {
    let status = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(ICON));
    if let (Some(button), Some(image)) = (status.button(mtm), image) {
        image.setTemplate(true);
        image.setSize(NSSize::new(ICON_SIDE, ICON_SIDE));
        button.setImage(Some(&image));
        button.setToolTip(Some(&NSString::from_str("Tomito vlv")));
        // SAFETY: the weight is a constant of AppKit. Zero is the size of the system.
        let font =
            unsafe { NSFont::monospacedDigitSystemFontOfSize_weight(0.0, NSFontWeightRegular) };
        button.setFont(Some(&font));
    }
    let menu = NSMenu::new(mtm);
    status.setMenu(Some(&menu));
    Item { status, menu, heading: NSMenuItem::new(mtm) }
}

fn fill(item: &Item, settings: &Settings, timer: &Snapshot, mtm: MainThreadMarker) {
    let language = settings.language;
    let toggle = match (timer.running, timer.started) {
        (true, _) => Text::Pause,
        (false, true) => Text::Resume,
        (false, false) => Text::Start,
    };
    item.menu.removeAllItems();
    item.menu.addItem(&item.heading);
    let groups: [&[(Choice, Text)]; 3] = [
        &[
            (Choice::Act(Action::Toggle), toggle),
            (Choice::Act(Action::Skip), Text::Skip),
            (Choice::Act(Action::Restart), Text::Restart),
        ],
        &[
            (Choice::Show(Page::Timer), Text::ShowTimer),
            (Choice::Show(Page::Preferences), Text::Preferences),
            (Choice::Show(Page::About), Text::AboutTitle),
        ],
        &[(Choice::Quit, Text::Quit)],
    ];
    for group in groups {
        item.menu.addItem(&NSMenuItem::separatorItem(mtm));
        for (choice, title) in group {
            item.menu.addItem(&menu_item(*choice, text(language, *title), mtm));
        }
    }
}

fn menu_item(choice: Choice, title: &str, mtm: MainThreadMarker) -> Retained<NSMenuItem> {
    let item = NSMenuItem::new(mtm);
    item.setTitle(&NSString::from_str(title));
    item.setTag(choice.tag());
    let delegate = NSApplication::sharedApplication(mtm).delegate();
    let target: Option<&AnyObject> = delegate.as_deref().map(AsRef::as_ref);
    // SAFETY: the delegate implements `choose:` and lives as long as the app.
    unsafe {
        item.setTarget(target);
        item.setAction(Some(sel!(choose:)));
    }
    item
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_survives_its_tag() {
        for choice in Choice::ALL {
            assert_eq!(Choice::from_tag(choice.tag()), Some(choice));
        }
        assert_eq!(Choice::from_tag(0), None);
        assert_eq!(Choice::from_tag(99), None);
    }
}
