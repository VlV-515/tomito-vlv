//! Local notifications.

use block2::RcBlock;
use objc2::runtime::{Bool, ProtocolObject};
use objc2_foundation::{NSBundle, NSError, NSString, NSUUID};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotificationRequest,
    UNNotificationSound, UNUserNotificationCenter,
};
use tomito_core::{phase_complete, phase_next, Language, Phase};

use crate::delegate::Delegate;

/// The center, or nothing outside of an app bundle, where asking for it would end the process.
fn center() -> Option<objc2::rc::Retained<UNUserNotificationCenter>> {
    NSBundle::mainBundle().bundleIdentifier()?;
    Some(UNUserNotificationCenter::currentNotificationCenter())
}

/// Asks for permission. macOS shows the question only once.
pub fn prepare(delegate: &Delegate) {
    let Some(center) = center() else { return };
    center.setDelegate(Some(ProtocolObject::from_ref(delegate)));
    let done = RcBlock::new(|_: Bool, _: *mut NSError| {});
    center.requestAuthorizationWithOptions_completionHandler(
        UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
        &done,
    );
}

/// Tells that a phase ended.
pub fn phase_ended(language: Language, finished: Phase, next: Phase) {
    let Some(center) = center() else { return };
    let content = UNMutableNotificationContent::new();
    content.setTitle(&NSString::from_str(&phase_complete(language, finished)));
    content.setBody(&NSString::from_str(phase_next(language, next)));
    content.setSound(Some(&UNNotificationSound::defaultSound()));
    let id = NSUUID::new().UUIDString();
    let request = UNNotificationRequest::requestWithIdentifier_content_trigger(&id, &content, None);
    center.addNotificationRequest_withCompletionHandler(&request, None);
}
