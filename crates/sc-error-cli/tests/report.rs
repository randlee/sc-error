//! REQ-SEC-0005. Compare actual stderr and the status returned by main.
use sc_error::{Error, standard};
use sc_error_cli::{ExitTable, report, report_exit};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() == Some(std::ffi::OsStr::new("--render")) {
        let helper = args.next().unwrap();
        let json = args.next().unwrap() == "json";
        let table: &ExitTable = if args.next().unwrap() == "mapped" {
            &[(standard::USAGE, 3)]
        } else {
            &[]
        };
        let error = Error::usage("missing file").with_hint("Supply a path.");
        return if helper == "report_exit" {
            report_exit(&error, json, table)
        } else {
            ExitCode::from(report(&error, json, table))
        };
    }

    let exe = std::env::current_exe().unwrap();
    for format in ["text", "json"] {
        for (mapping, code) in [("mapped", 3), ("unmapped", 1)] {
            let render = |helper: &str| {
                Command::new(&exe)
                    .args(["--render", helper, format, mapping])
                    .output()
                    .unwrap()
            };
            let original = render("report");
            let actual = render("report_exit");
            assert_eq!(original.status.code(), Some(code));
            assert_eq!(actual.status.code(), Some(code));
            assert!(actual.stdout.is_empty());
            assert!(!original.stderr.is_empty());
            assert_eq!(actual.stderr, original.stderr);
        }
    }
    ExitCode::SUCCESS
}
