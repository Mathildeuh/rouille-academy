use chat::{parse, Command, CommandError};

#[test]
fn commands() {
    assert_eq!(parse("/nick ferris"), Ok(Command::Nick("ferris".into())));
    assert_eq!(parse("  /join #rust  "), Ok(Command::Join("#rust".into())));
    assert_eq!(parse("/msg bob hi there"), Ok(Command::Private { to: "bob".into(), text: "hi there".into() }));
    assert_eq!(parse("/quit"), Ok(Command::Quit));
}

#[test]
fn a_message() {
    assert_eq!(parse("hello everyone"), Ok(Command::Message("hello everyone".into())));
    assert_eq!(parse("  how are you?  "), Ok(Command::Message("how are you?".into())));
}

#[test]
fn errors() {
    assert_eq!(parse(""), Err(CommandError::Empty));
    assert_eq!(parse("   "), Err(CommandError::Empty));
    assert_eq!(parse("/dance"), Err(CommandError::Unknown("dance".into())));
    assert_eq!(parse("/nick"), Err(CommandError::MissingArgument("nick".into())));
    assert_eq!(parse("/join"), Err(CommandError::MissingArgument("join".into())));
    assert_eq!(parse("/msg bob"), Err(CommandError::MissingArgument("msg".into())));
    assert_eq!(parse("/join rust"), Err(CommandError::InvalidRoom("rust".into())));
    assert_eq!(parse("/join #"), Err(CommandError::InvalidRoom("#".into())));
}
