//! Runs the windows in the `windows` binary, next to this one.
//!
//! It exits with its last window, and macOS then takes back all the memory of the web view. Both
//! sides write the messages of `tomito_core`, one per line. When this process ends, the pipe
//! closes and the windows close too.

use std::cell::RefCell;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::thread;

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2_app_kit::NSApplication;
use objc2_foundation::NSOperationQueue;
use tomito_core::{decode, encode, Page, ToAgent, ToWindows};

use crate::engine;

thread_local! {
    static CHILD: RefCell<Option<Child>> = const { RefCell::new(None) };
}

/// Opens a page, or brings it to the front.
pub fn show(page: Page) {
    // Sending fails when the process already ended; a new one takes its place.
    if !send(ToWindows::Show(page)) {
        if let Err(error) = open(page) {
            eprintln!("windows: {error}");
        }
    }
}

/// Sends a message, if there are windows.
pub fn send(message: ToWindows) -> bool {
    CHILD.with_borrow_mut(|child| {
        let input = child.as_mut().and_then(|child| child.stdin.as_mut());
        input.is_some_and(|input| writeln!(input, "{}", encode(&message)).is_ok())
    })
}

fn open(page: Page) -> std::io::Result<()> {
    let mut child = Command::new(std::env::current_exe()?.with_file_name("windows"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let id = child.id();
    let output = child.stdout.take().expect("the output is piped");
    CHILD.set(Some(child));
    if let Some(snapshot) = engine::snapshot() {
        send(ToWindows::Timer(snapshot));
    }
    send(ToWindows::Show(page));
    thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if let Some(message) = decode(&line) {
                on_main(move |mtm| receive(message, mtm));
            }
        }
        on_main(move |_| closed(id));
    });
    Ok(())
}

fn receive(message: ToAgent, mtm: MainThreadMarker) {
    match message {
        ToAgent::Act(action) => engine::act(action, mtm),
        ToAgent::SettingsChanged => engine::reload_settings(mtm),
        ToAgent::Quit => NSApplication::sharedApplication(mtm).terminate(None),
    }
}

fn closed(id: u32) {
    let ended = CHILD.with_borrow_mut(|child| child.take_if(|child| child.id() == id));
    if let Some(mut child) = ended {
        // It is about to exit. Waiting lets the system forget it.
        thread::spawn(move || child.wait());
    }
}

fn on_main(work: impl Fn(MainThreadMarker) + Send + 'static) {
    let block = RcBlock::new(move || {
        if let Some(mtm) = MainThreadMarker::new() {
            work(mtm);
        }
    });
    // SAFETY: the closure is Send, and the main queue runs it on the main thread.
    unsafe { NSOperationQueue::mainQueue().addOperationWithBlock(&block) };
}
