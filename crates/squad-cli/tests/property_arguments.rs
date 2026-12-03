use clap::Parser;
use proptest::prelude::*;
use squad_cli::args::{Cli, Command};

proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_cli_argument_decoding(args in prop::collection::vec(prop_oneof![
        ".{0,128}",
        proptest::sample::select(vec!["--resume", "--mcp-http", "send", "--quote", "--json", "sessions", "export", "--file", "--plain"]).prop_map(str::to_owned)
    ], 0..20)) {
        if let Err(error) = Cli::try_parse_from(std::iter::once("squad".to_owned()).chain(args)) {
            prop_assert!(!error.to_string().is_empty());
        }
    }
    #[test]
    fn property_cli_send_preserves_literal_message(message in ".{0,256}") {
        let result = Cli::try_parse_from(["squad", "send", "--", &message]);
        if message.is_empty() {
            let error = result.unwrap_err();
            prop_assert_eq!(error.kind(), clap::error::ErrorKind::MissingRequiredArgument);
            prop_assert!(!error.to_string().is_empty());
        } else {
            let parsed = result.unwrap();
            prop_assert!(matches!(parsed.command, Some(Command::Send(send)) if send.message == message));
        }
    }
}

#[cfg(unix)]
proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_cli_os_argument_bytes(bytes in prop::collection::vec(any::<u8>(), 0..256)) {
        use std::os::unix::ffi::OsStringExt;
        let args = [std::ffi::OsString::from("squad"), std::ffi::OsString::from_vec(bytes)];
        if let Err(error) = Cli::try_parse_from(args) {
            prop_assert!(!error.to_string().is_empty());
        }
    }
}

#[test]
fn regression_empty_send_message_returns_diagnostic() {
    let error = Cli::try_parse_from(["squad", "send", "--", ""]).unwrap_err();
    assert_eq!(
        error.kind(),
        clap::error::ErrorKind::MissingRequiredArgument
    );
    assert!(error.to_string().contains("Supply a message"));
}
