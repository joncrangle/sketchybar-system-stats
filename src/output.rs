//! Printing that survives a closed stdout or stderr.
//!
//! `println!` and `eprintln!` panic when the reader has gone away, which happens
//! when the shell or bar that launched the provider exits. Losing a log line is
//! not a reason to stop sending stats, so these macros ignore write errors.

macro_rules! out {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stdout(), $($arg)*);
    }};
}

macro_rules! err {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

pub(crate) use {err, out};
