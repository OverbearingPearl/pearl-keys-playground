//! What a launch can ask for before a terminal opens.
//!
//! The playground has one argument worth answering outside the screen: the
//! version. A person asking for it gets one line and no raw mode, so the
//! answer never needs a terminal that can be put back.

use std::ffi::OsStr;

use crate::terminal::Support;

/// Whether the arguments ask this binary to print its version and leave.
/// The program name is the first argument and is never a request.
pub fn version_requested(args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> bool {
    args.into_iter()
        .skip(1)
        .any(|arg| matches!(arg.as_ref().to_str(), Some("--version" | "-V")))
}

/// The line a launch prints when it asks for the version.
/// The number is the package version Cargo stamped into this binary.
pub fn version_line() -> String {
    format!("pearl-keys {}", env!("CARGO_PKG_VERSION"))
}

/// The support tier a launch asked to simulate with `--tier`.
pub fn requested_tier(args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Option<Support> {
    let mut args = args.into_iter().skip(1);
    while let Some(arg) = args.next() {
        let Some(text) = arg.as_ref().to_str() else {
            continue;
        };
        let value: Option<String> = if let Some(value) = text.strip_prefix("--tier=") {
            Some(value.to_string())
        } else if text == "--tier" {
            args.next()
                .and_then(|value| value.as_ref().to_str().map(String::from))
        } else {
            None
        };
        if let Some(value) = value {
            return match value.to_ascii_lowercase().as_str() {
                "full" => Some(Support::Full),
                "degraded" => Some(Support::Degraded),
                "legacy" => Some(Support::Legacy),
                _ => None,
            };
        }
    }
    None
}
