//! The desktop's light or dark and contrast preference on Linux (#1239),
//! from the settings portal (`org.freedesktop.appearance`).
//!
//! Everything that decides something is here, in plain code tested on
//! every system: what a value means, what each failure does and when the
//! caller hears of a change. Only the session bus is behind [`Bus`].
//! [`follow`] blocks; run it on a thread of its own.

/// What the portal last said. The default means "no values": Text³ then
/// draws as it did without the portal.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Appearance {
    /// `color-scheme`; `None` when the desktop does not say.
    pub dark: Option<bool>,
    /// `contrast` is 1.
    pub high_contrast: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    ColorScheme,
    Contrast,
}

/// What is asked over the bus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    /// The bus daemon: who owns the portal's name.
    Owner,
    /// The portal's `ReadOne`.
    ReadOne(Setting),
    /// The portal's `Read`, for portals without `ReadOne`.
    Read(Setting),
}

/// What arrives from the bus. `value` is `None` for anything but a plain
/// 32-bit number (the portal's reply shapes already unwrapped).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// The answer to a read.
    Value { to: u32, value: Option<u32> },
    /// The answer to [`Call::Owner`].
    Owner { to: u32, name: String },
    /// A call failed, with the D-Bus error name.
    Error { to: u32, name: String },
    /// A `SettingChanged` signal, from whoever sent it.
    Changed {
        sender: String,
        setting: Setting,
        value: Option<u32>,
    },
    /// The bus daemon says who owns the portal's name now; empty when
    /// nobody does.
    OwnerChanged { name: String },
}

/// The session bus as [`follow`] uses it.
pub trait Bus {
    /// Ask for the portal's change signals and for news of its name's
    /// owner. False when the bus is gone.
    fn subscribe(&mut self) -> bool;
    /// Send a call without waiting; its serial, or `None` when the bus is
    /// gone.
    fn send(&mut self, call: Call) -> Option<u32>;
    /// Wait for the next message of interest; `None` when the bus is gone.
    fn receive(&mut self) -> Option<Message>;
}

/// Connect to the session bus, on the thread that will [`follow`] it;
/// `None` when there is none.
pub type Connect = Box<dyn FnOnce() -> Option<Box<dyn Bus>> + Send>;

/// The real session bus on Linux; `None` on other systems, whose themes
/// are the window library's business.
pub fn system_portal() -> Option<Connect> {
    #[cfg(target_os = "linux")]
    return Some(Box::new(crate::appearance_bus::connect));
    #[cfg(not(target_os = "linux"))]
    None
}

/// `color-scheme`: 1 is dark, 2 is light; 0 and unknown values are light,
/// as GNOME's Light style reports 0.
fn dark(value: Option<u32>) -> Option<bool> {
    value.map(|v| v == 1)
}

/// Errors that mean there is no portal or no such key. Anything else, a
/// time-out among them, says nothing about the values.
fn means_absent(error: &str) -> bool {
    matches!(
        error,
        "org.freedesktop.DBus.Error.ServiceUnknown"
            | "org.freedesktop.DBus.Error.NameHasNoOwner"
            | "org.freedesktop.DBus.Error.UnknownObject"
            | "org.freedesktop.DBus.Error.UnknownInterface"
            | "org.freedesktop.DBus.Error.UnknownMethod"
            | "org.freedesktop.DBus.Error.Spawn.ServiceNotFound"
            | "org.freedesktop.portal.Error.NotFound"
    )
}

/// The calls awaiting an answer, the newest of each kind only.
#[derive(Default)]
struct Pending([Option<(u32, Call)>; 3]);

impl Pending {
    fn slot(call: Call) -> usize {
        match call {
            Call::Owner => 0,
            Call::ReadOne(Setting::ColorScheme) | Call::Read(Setting::ColorScheme) => 1,
            Call::ReadOne(Setting::Contrast) | Call::Read(Setting::Contrast) => 2,
        }
    }

    fn send(&mut self, bus: &mut dyn Bus, call: Call) -> Option<()> {
        let serial = bus.send(call)?;
        self.0[Self::slot(call)] = Some((serial, call));
        Some(())
    }

    fn take(&mut self, to: u32) -> Option<Call> {
        let slot = self.0.iter_mut().find(|p| p.is_some_and(|p| p.0 == to))?;
        slot.take().map(|p| p.1)
    }

    fn reading(&self) -> bool {
        self.0[1].is_some() || self.0[2].is_some()
    }
}

struct Seen<F> {
    now: Appearance,
    changed: F,
}

impl<F: FnMut(Appearance)> Seen<F> {
    fn set(&mut self, new: Appearance) {
        if new != self.now {
            self.now = new;
            (self.changed)(new);
        }
    }

    fn apply(&mut self, setting: Setting, value: Option<u32>) {
        let mut new = self.now;
        match setting {
            Setting::ColorScheme => new.dark = dark(value),
            Setting::Contrast => new.high_contrast = value == Some(1),
        }
        self.set(new);
    }
}

/// Read the portal's values and follow their changes until the bus is
/// lost. `start` is what the caller already draws; `changed` hears of
/// every value that differs from it, and of nothing else.
///
/// No bus, no portal or no key drops the value. A slow or failing portal,
/// one that goes away and a lost bus keep it. Nothing is retried: a new
/// owner of the portal's name is read again.
pub fn follow(connect: Connect, start: Appearance, changed: impl FnMut(Appearance)) {
    let mut seen = Seen {
        now: start,
        changed,
    };
    match connect() {
        Some(mut bus) => {
            run(bus.as_mut(), &mut seen);
        }
        None => seen.set(Appearance::default()),
    }
}

const READS: [Call; 2] = [
    Call::ReadOne(Setting::ColorScheme),
    Call::ReadOne(Setting::Contrast),
];

/// `None` when the bus is lost.
fn run(bus: &mut dyn Bus, seen: &mut Seen<impl FnMut(Appearance)>) -> Option<()> {
    // Subscribed before reading, so no change falls between the two.
    if !bus.subscribe() {
        return None;
    }
    let mut pending = Pending::default();
    // The unique name of the portal, the only sender of signals taken.
    let mut owner: Option<String> = None;
    let mut had_owner = false;
    pending.send(bus, Call::Owner)?;
    for call in READS {
        pending.send(bus, call)?;
    }
    loop {
        match bus.receive()? {
            Message::Value { to, value } => match pending.take(to) {
                Some(Call::ReadOne(s) | Call::Read(s)) => seen.apply(s, value),
                Some(Call::Owner) | None => {}
            },
            Message::Owner { to, name } => match pending.take(to) {
                Some(Call::Owner) => {
                    had_owner = true;
                    owner = Some(name);
                }
                // A read answered with a string: a wrong type.
                Some(Call::ReadOne(s) | Call::Read(s)) => seen.apply(s, None),
                None => {}
            },
            Message::Error { to, name } => match pending.take(to) {
                Some(Call::ReadOne(s)) if name == "org.freedesktop.DBus.Error.UnknownMethod" => {
                    pending.send(bus, Call::Read(s))?;
                }
                Some(Call::ReadOne(s) | Call::Read(s)) if means_absent(&name) => {
                    seen.apply(s, None);
                }
                _ => {}
            },
            Message::Changed {
                sender,
                setting,
                value,
            } => {
                if owner.as_deref() == Some(sender.as_str()) {
                    seen.apply(setting, value);
                }
            }
            Message::OwnerChanged { name } => {
                if name.is_empty() {
                    owner = None;
                    continue;
                }
                // Reads still waiting when the first owner appears are
                // what starts it: it answers them. Any later owner, and
                // one that appears after the reads failed, is read again.
                let again = had_owner || !pending.reading();
                had_owner = true;
                owner = Some(name);
                if again {
                    for call in READS {
                        pending.send(bus, call)?;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "appearance_tests.rs"]
mod tests;
