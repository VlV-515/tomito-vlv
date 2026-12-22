//! Receives the events of the application, its menu, the notifications and the sleep of the Mac.

use block2::DynBlock;
use objc2::rc::Retained;
use objc2::runtime::NSObject;
use objc2::{define_class, msg_send, sel, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSApplicationDelegate, NSMenuItem, NSWorkspace, NSWorkspaceDidWakeNotification,
    NSWorkspaceWillSleepNotification,
};
use objc2_foundation::{NSNotification, NSObjectProtocol};
use objc2_user_notifications::{
    UNNotification, UNNotificationPresentationOptions, UNNotificationResponse,
    UNUserNotificationCenter, UNUserNotificationCenterDelegate,
};
use tomito_core::Page;

use crate::status_item::Choice;
use crate::{engine, notifications, windows};

define_class!(
    // SAFETY: NSObject has no subclassing requirements and the class does not implement Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    pub struct Delegate;

    // SAFETY: NSObjectProtocol has no safety requirements.
    unsafe impl NSObjectProtocol for Delegate {}

    // SAFETY: the methods have the signatures that the protocol declares.
    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, _: &NSNotification) {
            self.watch_sleep();
            engine::start(self.mtm());
            windows::show(Page::Timer);
            notifications::prepare(self);
        }

        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn should_handle_reopen(&self, _: &NSApplication, _: bool) -> bool {
            windows::show(Page::Timer);
            false
        }
    }

    // SAFETY: the methods have the signatures that the protocol declares.
    unsafe impl UNUserNotificationCenterDelegate for Delegate {
        /// Without this, macOS hides the notification while the app is in front.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            _: &UNUserNotificationCenter,
            _: &UNNotification,
            done: &DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            done.call((UNNotificationPresentationOptions::Banner
                | UNNotificationPresentationOptions::List
                | UNNotificationPresentationOptions::Sound,));
        }

        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn did_receive(
            &self,
            _: &UNUserNotificationCenter,
            _: &UNNotificationResponse,
            done: &DynBlock<dyn Fn()>,
        ) {
            windows::show(Page::Timer);
            done.call(());
        }
    }

    impl Delegate {
        #[unsafe(method(choose:))]
        fn choose(&self, item: &NSMenuItem) {
            match Choice::from_tag(item.tag()) {
                Some(Choice::Act(action)) => engine::act(action, self.mtm()),
                Some(Choice::Show(page)) => windows::show(page),
                Some(Choice::Quit) => NSApplication::sharedApplication(self.mtm()).terminate(None),
                None => {}
            }
        }

        #[unsafe(method(willSleep:))]
        fn will_sleep(&self, _: &NSNotification) {
            engine::will_sleep(self.mtm());
        }

        #[unsafe(method(didWake:))]
        fn did_wake(&self, _: &NSNotification) {
            engine::did_wake(self.mtm());
        }
    }
);

impl Delegate {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        // SAFETY: `init` of NSObject takes no arguments.
        unsafe { msg_send![super(this), init] }
    }

    fn watch_sleep(&self) {
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        // SAFETY: both methods exist, take a notification, and this object lives as long as the
        // app. The names are constants of AppKit.
        unsafe {
            let sleep = Some(NSWorkspaceWillSleepNotification);
            center.addObserver_selector_name_object(self, sel!(willSleep:), sleep, None);
            let wake = Some(NSWorkspaceDidWakeNotification);
            center.addObserver_selector_name_object(self, sel!(didWake:), wake, None);
        }
    }
}
