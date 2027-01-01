use std::collections::VecDeque;
use std::sync::mpsc;

use super::*;

const PORTAL: &str = ":1.7";

/// What the scripted portal does with a read.
#[derive(Clone)]
enum Answer {
    Value(Option<u32>),
    Error(&'static str),
    Never,
}

/// A bus that answers reads from a script, then plays `later` and is lost.
struct Fake {
    scheme: Answer,
    contrast: Answer,
    /// `ReadOne` is unknown: only `Read` answers.
    old: bool,
    running: bool,
    subscribed: bool,
    serial: u32,
    queue: VecDeque<Message>,
    later: VecDeque<Message>,
    sent: mpsc::Sender<Call>,
}

impl Bus for Fake {
    fn subscribe(&mut self) -> bool {
        self.subscribed = true;
        true
    }

    fn send(&mut self, call: Call) -> Option<u32> {
        assert!(self.subscribed, "subscribed before the first call");
        self.serial += 1;
        let to = self.serial;
        let _ = self.sent.send(call);
        let answer = match call {
            Call::Owner if self.running => {
                self.queue.push_back(Message::Owner {
                    to,
                    name: PORTAL.into(),
                });
                return Some(to);
            }
            Call::Owner => Answer::Error("org.freedesktop.DBus.Error.NameHasNoOwner"),
            Call::ReadOne(_) if self.old => {
                Answer::Error("org.freedesktop.DBus.Error.UnknownMethod")
            }
            Call::ReadOne(s) | Call::Read(s) => match s {
                Setting::ColorScheme => self.scheme.clone(),
                Setting::Contrast => self.contrast.clone(),
            },
        };
        match answer {
            Answer::Value(value) => self.queue.push_back(Message::Value { to, value }),
            Answer::Error(e) => self.queue.push_back(Message::Error { to, name: e.into() }),
            Answer::Never => {}
        }
        Some(to)
    }

    fn receive(&mut self) -> Option<Message> {
        self.queue.pop_front().or_else(|| self.later.pop_front())
    }
}

fn fake(scheme: Answer, contrast: Answer) -> (Fake, mpsc::Receiver<Call>) {
    let (sent, calls) = mpsc::channel();
    let bus = Fake {
        scheme,
        contrast,
        old: false,
        running: true,
        subscribed: false,
        serial: 0,
        queue: VecDeque::new(),
        later: VecDeque::new(),
        sent,
    };
    (bus, calls)
}

/// Every change reported, in order.
fn changes(bus: Fake, start: Appearance) -> Vec<Appearance> {
    let mut out = Vec::new();
    follow(
        Box::new(move || Some(Box::new(bus) as Box<dyn Bus>)),
        start,
        |a| out.push(a),
    );
    out
}

fn look(dark: Option<bool>, high_contrast: bool) -> Appearance {
    Appearance {
        dark,
        high_contrast,
    }
}

fn changed(sender: &str, setting: Setting, value: Option<u32>) -> Message {
    Message::Changed {
        sender: sender.into(),
        setting,
        value,
    }
}

const NOT_FOUND: &str = "org.freedesktop.portal.Error.NotFound";

#[test]
fn values_map_to_dark_light_and_contrast() {
    use Answer::{Error, Value};
    let start = look(Some(true), true);
    for (scheme, dark) in [
        (Value(Some(0)), Some(false)),
        (Value(Some(1)), Some(true)),
        (Value(Some(2)), Some(false)),
        (Value(Some(3)), Some(false)),
        (Value(Some(u32::MAX)), Some(false)),
        (Value(None), None), // a wrong type
        (Error(NOT_FOUND), None),
    ] {
        let (bus, _) = fake(scheme, Value(Some(0)));
        let last = changes(bus, start).last().copied();
        assert_eq!(last, Some(look(dark, false)));
    }
    for (contrast, high) in [
        (Value(Some(0)), false),
        (Value(Some(1)), true),
        (Value(Some(2)), false),
        (Value(None), false),
        (Error(NOT_FOUND), false),
    ] {
        let (bus, _) = fake(Value(Some(1)), contrast);
        let last = changes(bus, Appearance::default()).last().copied();
        assert_eq!(last, Some(look(Some(true), high)));
    }
}

#[test]
fn an_older_portal_is_read_with_read() {
    let (mut bus, calls) = fake(Answer::Value(Some(2)), Answer::Value(Some(1)));
    bus.old = true;
    let out = changes(bus, Appearance::default());
    assert_eq!(out.last(), Some(&look(Some(false), true)));
    assert!(calls.try_iter().any(|c| c == Call::Read(Setting::Contrast)));
}

#[test]
fn nothing_is_reported_when_nothing_changes() {
    let (mut bus, _) = fake(Answer::Value(Some(1)), Answer::Value(Some(0)));
    for _ in 0..1000 {
        bus.later
            .push_back(changed(PORTAL, Setting::ColorScheme, Some(1)));
        bus.later
            .push_back(changed(PORTAL, Setting::Contrast, Some(0)));
    }
    assert_eq!(changes(bus, look(Some(true), false)), []);
}

#[test]
fn changes_are_taken_from_the_portal_only() {
    let (mut bus, _) = fake(Answer::Value(Some(1)), Answer::Value(Some(0)));
    bus.later.extend([
        changed(":1.99", Setting::ColorScheme, Some(2)),
        changed("org.freedesktop.portal.Desktop", Setting::Contrast, Some(1)),
        changed(PORTAL, Setting::ColorScheme, Some(2)),
        changed(PORTAL, Setting::Contrast, Some(1)),
    ]);
    let start = look(Some(true), false);
    assert_eq!(
        changes(bus, start),
        [look(Some(false), false), look(Some(false), true)]
    );
}

#[test]
fn absence_drops_the_values() {
    for error in [
        "org.freedesktop.DBus.Error.ServiceUnknown",
        "org.freedesktop.DBus.Error.NameHasNoOwner",
        "org.freedesktop.DBus.Error.UnknownObject",
        "org.freedesktop.DBus.Error.UnknownInterface",
        "org.freedesktop.DBus.Error.UnknownMethod",
        NOT_FOUND,
    ] {
        let (mut bus, _) = fake(Answer::Error(error), Answer::Error(error));
        bus.running = false;
        let out = changes(bus, look(Some(false), true));
        assert_eq!(out.last(), Some(&Appearance::default()), "{error}");
    }
    let mut out = Vec::new();
    follow(Box::new(|| None), look(Some(false), true), |a| out.push(a));
    assert_eq!(out, [Appearance::default()], "no session bus");
}

#[test]
fn a_time_out_or_failure_keeps_the_values() {
    for error in [
        "org.freedesktop.DBus.Error.NoReply",
        "org.freedesktop.DBus.Error.Timeout",
        "org.freedesktop.DBus.Error.TimedOut",
        "org.freedesktop.DBus.Error.AccessDenied",
        "org.freedesktop.DBus.Error.Spawn.ChildExited",
        "",
    ] {
        let (bus, _) = fake(Answer::Error(error), Answer::Error(error));
        assert_eq!(changes(bus, look(Some(false), true)), [], "{error}");
    }
}

#[test]
fn a_silent_portal_keeps_the_values_while_it_is_waited_for() {
    /// Never returns a message until the test lets go.
    struct Silent(mpsc::Receiver<()>);
    impl Bus for Silent {
        fn subscribe(&mut self) -> bool {
            true
        }
        fn send(&mut self, _call: Call) -> Option<u32> {
            Some(1)
        }
        fn receive(&mut self) -> Option<Message> {
            let _ = self.0.recv();
            None
        }
    }
    let (release, wait) = mpsc::channel();
    let (report, reports) = mpsc::channel();
    let thread = std::thread::spawn(move || {
        follow(
            Box::new(move || Some(Box::new(Silent(wait)) as Box<dyn Bus>)),
            look(Some(false), false),
            |a| report.send(a).unwrap(),
        );
    });
    assert!(
        reports
            .recv_timeout(std::time::Duration::from_millis(50))
            .is_err()
    );
    drop(release);
    thread.join().unwrap();
    assert!(reports.try_recv().is_err(), "a lost bus keeps the values");
}

#[test]
fn a_gone_portal_keeps_and_a_new_one_is_read_again() {
    let (mut bus, calls) = fake(Answer::Value(Some(1)), Answer::Value(Some(0)));
    bus.later.extend([
        Message::OwnerChanged {
            name: String::new(),
        },
        // From the portal that left.
        changed(PORTAL, Setting::ColorScheme, Some(2)),
        Message::OwnerChanged {
            name: ":1.8".into(),
        },
        changed(":1.8", Setting::Contrast, Some(1)),
    ]);
    let start = look(Some(true), false);
    assert_eq!(changes(bus, start), [look(Some(true), true)]);
    let calls: Vec<Call> = calls.try_iter().collect();
    assert_eq!(calls.len(), 5, "owner, two reads, two reads again");
}

#[test]
fn the_portal_that_the_reads_start_is_not_read_twice() {
    let (mut bus, calls) = fake(Answer::Never, Answer::Never);
    bus.running = false;
    bus.later.extend([
        Message::OwnerChanged {
            name: PORTAL.into(),
        },
        // The answers to the first reads (serials 2 and 3).
        Message::Value {
            to: 2,
            value: Some(2),
        },
        Message::Value {
            to: 3,
            value: Some(0),
        },
        changed(PORTAL, Setting::ColorScheme, Some(1)),
    ]);
    assert_eq!(
        changes(bus, Appearance::default()),
        [look(Some(false), false), look(Some(true), false)]
    );
    assert_eq!(calls.try_iter().count(), 3);
}

#[test]
fn a_portal_that_appears_later_is_read() {
    let gone = "org.freedesktop.DBus.Error.ServiceUnknown";
    let (mut bus, calls) = fake(Answer::Error(gone), Answer::Error(gone));
    bus.running = false;
    bus.later.push_back(Message::OwnerChanged {
        name: PORTAL.into(),
    });
    changes(bus, Appearance::default());
    assert_eq!(calls.try_iter().count(), 5);
}

#[test]
fn a_read_answered_with_a_string_is_a_wrong_type() {
    let (mut bus, _) = fake(Answer::Never, Answer::Never);
    // Serial 2 is the read of the scheme.
    bus.later.push_back(Message::Owner {
        to: 2,
        name: "dark".into(),
    });
    assert_eq!(
        changes(bus, look(Some(true), false)),
        [Appearance::default()]
    );
}

#[test]
fn only_linux_has_a_portal() {
    assert_eq!(system_portal().is_some(), cfg!(target_os = "linux"));
}
