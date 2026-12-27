//! Exit-code mapping and error rendering for command-line applications.

use sc_error::{Class, Error, standard};
use std::io::{self, Write};

/// A caller-supplied error-class to process-exit-code table. [REQ-SEC-0002]
pub type ExitTable = [(Class, u8)];

/// Default exit codes: argument and usage errors use 2; all other classes use 1.
/// [REQ-SEC-0002]
pub const DEFAULT_EXIT: &ExitTable = &[(standard::ARGUMENT, 2), (standard::USAGE, 2)];

/// Returns the configured exit code for `error`, or 1 when its class is absent.
/// [REQ-SEC-0002]
#[must_use]
pub fn exit_code(error: &Error, table: &ExitTable) -> u8 {
    exit_code_for_class(error.class().name(), table)
}

/// Returns the configured exit code for a class name, or 1 when it is absent.
/// [REQ-SEC-0002, REQ-RUN-0709]
#[must_use]
pub fn exit_code_for_class(class: &str, table: &ExitTable) -> u8 {
    table
        .iter()
        .find(|(candidate, _)| candidate.name() == class)
        .map_or(1, |(_, code)| *code)
}

/// Writes the message followed by each hint on its own line. [REQ-SEC-0003]
///
/// # Errors
///
/// Returns an error from `out` if writing any line fails.
pub fn write_text(out: &mut dyn Write, error: &Error) -> io::Result<()> {
    let fields = error.fields();
    write_text_parts(out, &fields.message, &fields.hints)
}

/// Writes message and hints from an sc-error/1 document's fields. [REQ-SEC-0003]
///
/// # Errors
///
/// Returns an error from `out` if writing any line fails.
pub fn write_text_parts(
    out: &mut dyn Write,
    message: &str,
    hints: impl IntoIterator<Item = impl AsRef<str>>,
) -> io::Result<()> {
    writeln!(out, "{message}")?;
    for hint in hints {
        writeln!(out, "{}", hint.as_ref())?;
    }
    Ok(())
}

/// Writes the complete sc-error/1 JSON document on one newline-terminated line.
/// [REQ-SEC-0003]
///
/// # Errors
///
/// Returns an error from `out` if writing the document fails.
pub fn write_json(out: &mut dyn Write, error: &Error) -> io::Result<()> {
    writeln!(out, "{}", error.to_json())
}

/// Renders an error to stderr and returns its exit code. Use for an argument
/// error or a failure before an operation is selected. [REQ-SEC-0003, REQ-RUN-0709]
#[must_use]
pub fn report(error: &Error, json: bool, table: &ExitTable) -> u8 {
    let mut stderr = io::stderr().lock();
    let written = if json {
        write_json(&mut stderr, error)
    } else {
        write_text(&mut stderr, error)
    };
    // The process must return its configured exit code even if stderr is closed.
    let _ = written;
    exit_code(error, table)
}

/// Renders the error to stderr exactly like [`report`] and returns a status
/// that `main` can return directly. [REQ-SEC-0005]
///
/// ```
/// use sc_error::Error;
/// use sc_error_cli::{DEFAULT_EXIT, report_exit};
/// use std::process::ExitCode;
///
/// let error = Error::usage("missing file");
/// assert_eq!(report_exit(&error, false, DEFAULT_EXIT), ExitCode::from(2));
/// ```
pub fn report_exit(error: &Error, json: bool, table: &ExitTable) -> std::process::ExitCode {
    std::process::ExitCode::from(report(error, json, table))
}

#[cfg(test)]
mod tests {
    use super::{
        DEFAULT_EXIT, ExitTable, exit_code, exit_code_for_class, write_json, write_text,
        write_text_parts,
    };
    use sc_error::{Error, standard};

    sc_error::error_codes! {
        classes { TEST = "A class used to test caller-supplied CLI exit codes." }
        TEST_FAILURE => TEST, Error, "test failure", "retry the test";
    }

    // REQ-SEC-0002: defaults, custom mappings and missing-table fallback.
    #[test]
    fn exit_codes_follow_the_caller_table_and_default() {
        assert_eq!(
            exit_code(&Error::argument("size", "a number", "big"), DEFAULT_EXIT),
            2
        );
        assert_eq!(
            exit_code(&standard::err_usage("invalid invocation"), DEFAULT_EXIT),
            2
        );
        assert_eq!(
            exit_code(&standard::err_io("file unavailable"), DEFAULT_EXIT),
            1
        );
        assert_eq!(
            exit_code(&Error::internal("unexpected state"), DEFAULT_EXIT),
            1
        );

        let custom: &ExitTable = &[(TEST, 3)];
        assert_eq!(exit_code(&test_failure(), custom), 3);
        assert_eq!(exit_code_for_class("INTERNAL", custom), 1);
    }

    // REQ-SEC-0003: the message is first and hints preserve their order.
    #[test]
    fn text_output_contains_message_then_each_hint() {
        let error = Error::argument("size", "a number", "big").with_hint("Retry with 12.");
        let mut output = Vec::new();
        write_text(&mut output, &error).expect("writing to Vec cannot fail");
        assert_eq!(
            output,
            b"argument `size` must be a number; got big\nRetry with 12.\nPass `size` as a number.\n"
        );
    }

    #[test]
    fn text_parts_accept_borrowed_and_owned_hint_strings() {
        let mut borrowed = Vec::new();
        let mut owned = Vec::new();
        let borrowed_hints = ["one", "two"];
        write_text_parts(&mut borrowed, "message", borrowed_hints.as_slice()).unwrap();
        let owned_hints = [String::from("one"), String::from("two")];
        write_text_parts(&mut owned, "message", owned_hints.as_slice()).unwrap();
        assert_eq!(borrowed, b"message\none\ntwo\n");
        assert_eq!(owned, borrowed);
    }

    // REQ-SEC-0003: JSON output is the sc-error/1 document followed by one newline.
    #[test]
    fn json_output_matches_error_document() {
        let error = standard::err_io("file unavailable");
        let mut output = Vec::new();
        write_json(&mut output, &error).expect("writing to Vec cannot fail");
        let mut expected = error.to_json().into_bytes();
        expected.push(b'\n');
        assert_eq!(output, expected);
        assert!(output.ends_with(b"\n"));
    }
}
