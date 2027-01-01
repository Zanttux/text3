use zbus::zvariant::Value;

use super::*;

fn asked() -> Wire {
    encode(Call::ReadOne(Setting::ColorScheme)).unwrap()
}

fn reply(value: &Value<'_>) -> Option<Message> {
    let message = Wire::method_return(&asked().header())
        .unwrap()
        .build(value)
        .unwrap();
    decode(&message)
}

fn value_of(value: &Value<'_>) -> Option<u32> {
    match reply(value) {
        Some(Message::Value { value, .. }) => value,
        other => panic!("not a value: {other:?}"),
    }
}

fn signal(sender: &str, body: &(&str, &str, Value<'_>)) -> Option<Message> {
    let message = Wire::signal(PORTAL_PATH, SETTINGS, "SettingChanged")
        .unwrap()
        .sender(sender)
        .unwrap()
        .build(body)
        .unwrap();
    decode(&message)
}

#[test]
fn both_reply_shapes_are_read() {
    // ReadOne: a variant holding the number; Read: one variant more.
    assert_eq!(value_of(&Value::U32(1)), Some(1));
    assert_eq!(value_of(&Value::Value(Box::new(Value::U32(2)))), Some(2));
    let to = asked().primary_header().serial_num();
    let message = asked();
    let answer = Wire::method_return(&message.header())
        .unwrap()
        .build(&Value::U32(1))
        .unwrap();
    assert!(matches!(
        decode(&answer),
        Some(Message::Value { to: t, .. }) if t == message.primary_header().serial_num().get() && t > to.get()
    ));
}

#[test]
fn other_types_and_huge_values_are_no_value() {
    assert_eq!(value_of(&Value::from("1")), None);
    assert_eq!(value_of(&Value::I32(1)), None);
    assert_eq!(value_of(&Value::from(vec![1u32])), None);
    assert_eq!(value_of(&Value::from(vec![1u32; 100_000])), None);
    let deep = Value::Value(Box::new(Value::Value(Box::new(Value::U32(1)))));
    assert_eq!(value_of(&deep), None);
    let huge = "x".repeat(100_000);
    assert_eq!(value_of(&Value::from(huge.as_str())), None);
    assert_eq!(
        signal(
            ":1.7",
            &(NAMESPACE, COLOR_SCHEME, Value::from(huge.as_str()))
        ),
        None
    );
}

#[test]
fn a_change_signal_carries_its_sender() {
    assert_eq!(
        signal(":1.7", &(NAMESPACE, CONTRAST, Value::U32(1))),
        Some(Message::Changed {
            sender: ":1.7".into(),
            setting: Setting::Contrast,
            value: Some(1),
        })
    );
    assert_eq!(
        signal(":1.7", &(NAMESPACE, "accent-color", Value::U32(1))),
        None
    );
    assert_eq!(
        signal(":1.7", &("org.gnome", COLOR_SCHEME, Value::U32(1))),
        None
    );
}

#[test]
fn only_the_bus_daemon_tells_of_a_new_owner() {
    let owner = |sender: &str, name: &str| {
        let message = Wire::signal(DAEMON_PATH, DAEMON, "NameOwnerChanged")
            .unwrap()
            .sender(sender)
            .unwrap()
            .build(&(name, "", ":1.8"))
            .unwrap();
        decode(&message)
    };
    assert_eq!(
        owner(DAEMON, PORTAL),
        Some(Message::OwnerChanged {
            name: ":1.8".into()
        })
    );
    assert_eq!(owner(":1.99", PORTAL), None);
    assert_eq!(owner(DAEMON, "org.example.Other"), None);
}

#[test]
fn errors_carry_their_names() {
    let message = Wire::error(&asked().header(), "org.freedesktop.portal.Error.NotFound")
        .unwrap()
        .build(&("Requested setting not found",))
        .unwrap();
    assert!(matches!(
        decode(&message),
        Some(Message::Error { name, .. }) if name == "org.freedesktop.portal.Error.NotFound"
    ));
}

#[test]
fn the_calls_go_to_the_portal() {
    for (call, method) in [
        (Call::ReadOne(Setting::Contrast), "ReadOne"),
        (Call::Read(Setting::Contrast), "Read"),
    ] {
        let message = encode(call).unwrap();
        let header = message.header();
        assert_eq!(header.destination().unwrap().as_str(), PORTAL);
        assert_eq!(header.path().unwrap().as_str(), PORTAL_PATH);
        assert_eq!(header.interface().unwrap().as_str(), SETTINGS);
        assert_eq!(header.member().unwrap().as_str(), method);
        assert_eq!(
            message.body().deserialize::<(&str, &str)>().unwrap(),
            (NAMESPACE, CONTRAST)
        );
    }
    assert!(matches()[0].contains("sender='org.freedesktop.portal.Desktop'"));
}
