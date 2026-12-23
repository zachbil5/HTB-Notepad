//! Start-up timings for the cold-start benchmark (DESIGN.md#performance-budgets): printed to
//! stderr when the HTB_TIMINGS environment variable is set, otherwise
//! nothing. Not here: anything the app itself depends on.

use std::sync::OnceLock;
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();
static ENABLED: OnceLock<bool> = OnceLock::new();

fn enabled() -> bool {
    *ENABLED.get_or_init(|| std::env::var_os("HTB_TIMINGS").is_some())
}

fn since_start() -> f64 {
    START.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
}

/// Start the clock (first thing in `run`).
pub fn begin() {
    START.get_or_init(Instant::now);
}

/// Note that a start-up step was reached.
pub fn mark(step: &str) {
    if enabled() {
        eprintln!("[startup] {:8.1} ms  {step}", since_start());
    }
}

/// Run `f` and note how long it took.
pub fn time<T>(step: &str, f: impl FnOnce() -> T) -> T {
    if !enabled() {
        return f();
    }
    let t = Instant::now();
    let out = f();
    eprintln!("[startup] {:8.1} ms  {step} took {:.1} ms", since_start(), t.elapsed().as_secs_f64() * 1000.0);
    out
}
