//! The session bus behind [`crate::appearance::follow`] (#1239): the
//! calls it sends and what it makes of the messages that arrive. What
//! arrives is untrusted: anything of another type or size is no value.
//!
//! Every message comes through one stream, answers and signals alike, so
//! nothing waits for an answer while signals pile up: a flood holds back
//! the sender, not the memory.

use zbus::blocking::{Connection, MessageIterator};
use zbus::message::{Message as Wire, Type};
use zbus::zvariant::Value;

use crate::appearance::{Bus, Call, Message, Setting};

const DAEMON: &str = "org.freedesktop.DBus";
const DAEMON_PATH: &str = "/org/freedesktop/DBus";
const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
const SETTINGS: &str = "org.freedesktop.portal.Settings";
const NAMESPACE: &str = "org.freedesktop.appearance";
const COLOR_SCHEME: &str = "color-scheme";
const CONTRAST: &str = "contrast";
/// Far more than any message read here needs.
const MAX_BODY: usize = 1024;

struct Session {
    connection: Connection,
    messages: MessageIterator,
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn connect() -> Option<Box<dyn Bus>> {
    let connection = Connection::session().ok()?;
    // Before anything is sent, so no answer is missed.
    let messages = MessageIterator::from(&connection);
    Some(Box::new(Session {
        connection,
        messages,
    }))
}

impl Session {
    fn post(&self, message: Option<Wire>) -> Option<u32> {
        let message = message?;
        self.connection.send(&message).ok()?;
        Some(message.primary_header().serial_num().get())
    }
}

impl Bus for Session {
    fn subscribe(&mut self) -> bool {
        matches().iter().all(|rule| {
            let add = Wire::method_call(DAEMON_PATH, "AddMatch")
                .and_then(|m| m.destination(DAEMON))
                .and_then(|m| m.interface(DAEMON))
                .and_then(|m| m.build(&rule.as_str()));
            self.post(add.ok()).is_some()
        })
    }

    fn send(&mut self, call: Call) -> Option<u32> {
        self.post(encode(call))
    }

    fn receive(&mut self) -> Option<Message> {
        loop {
            let message = self.messages.next()?.ok()?;
            if let Some(message) = decode(&message) {
                return Some(message);
            }
        }
    }
}

/// The bus daemon passes on only these signals; it knows which connection
/// owns the portal's name.
fn matches() -> [String; 2] {
    [
        format!(
            "type='signal',sender='{PORTAL}',path='{PORTAL_PATH}',interface='{SETTINGS}',\
             member='SettingChanged',arg0='{NAMESPACE}'"
        ),
        format!(
            "type='signal',sender='{DAEMON}',path='{DAEMON_PATH}',interface='{DAEMON}',\
             member='NameOwnerChanged',arg0='{PORTAL}'"
        ),
    ]
}

fn encode(call: Call) -> Option<Wire> {
    let key = |s| match s {
        Setting::ColorScheme => COLOR_SCHEME,
        Setting::Contrast => CONTRAST,
    };
    match call {
        Call::Owner => Wire::method_call(DAEMON_PATH, "GetNameOwner")
            .and_then(|m| m.destination(DAEMON))
            .and_then(|m| m.interface(DAEMON))
            .and_then(|m| m.build(&PORTAL)),
        Call::ReadOne(s) | Call::Read(s) => {
            let method = if matches!(call, Call::Read(_)) {
                "Read"
            } else {
                "ReadOne"
            };
            Wire::method_call(PORTAL_PATH, method)
                .and_then(|m| m.destination(PORTAL))
                .and_then(|m| m.interface(SETTINGS))
                .and_then(|m| m.build(&(NAMESPACE, key(s))))
        }
    }
    .ok()
}

/// A 32-bit number, bare (`ReadOne`, signals) or in one more variant
/// (`Read`).
fn number(value: &Value<'_>) -> Option<u32> {
    match value {
        Value::U32(n) => Some(*n),
        Value::Value(inner) => match **inner {
            Value::U32(n) => Some(n),
            _ => None,
        },
        _ => None,
    }
}

fn decode(message: &Wire) -> Option<Message> {
    let header = message.header();
    let body = message.body();
    let small = body.len() <= MAX_BODY;
    match message.message_type() {
        Type::MethodReturn => {
            let to = header.reply_serial()?.get();
            if small && let Ok(name) = body.deserialize::<&str>() {
                return Some(Message::Owner {
                    to,
                    name: name.to_owned(),
                });
            }
            let value = small
                .then(|| body.deserialize::<Value<'_>>().ok())
                .flatten()
                .and_then(|v| number(&v));
            Some(Message::Value { to, value })
        }
        Type::Error => Some(Message::Error {
            to: header.reply_serial()?.get(),
            name: header.error_name()?.as_str().to_owned(),
        }),
        Type::Signal if small => {
            let sender = header.sender()?.as_str().to_owned();
            let interface = header.interface()?.as_str();
            let member = header.member()?.as_str();
            let path = header.path()?.as_str();
            match (path, interface, member) {
                (PORTAL_PATH, SETTINGS, "SettingChanged") => {
                    let (namespace, key, value) =
                        body.deserialize::<(&str, &str, Value<'_>)>().ok()?;
                    let setting = match (namespace, key) {
                        (NAMESPACE, COLOR_SCHEME) => Setting::ColorScheme,
                        (NAMESPACE, CONTRAST) => Setting::Contrast,
                        _ => return None,
                    };
                    Some(Message::Changed {
                        sender,
                        setting,
                        value: number(&value),
                    })
                }
                (DAEMON_PATH, DAEMON, "NameOwnerChanged") if sender == DAEMON => {
                    let (name, _, new) = body.deserialize::<(&str, &str, &str)>().ok()?;
                    (name == PORTAL).then(|| Message::OwnerChanged {
                        name: new.to_owned(),
                    })
                }
                _ => None,
            }
        }
        Type::Signal | Type::MethodCall => None,
    }
}

#[cfg(test)]
#[path = "appearance_bus_tests.rs"]
mod tests;
