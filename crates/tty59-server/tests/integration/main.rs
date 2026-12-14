//! Consolidated integration test binary for `tty59-server`.
//!
//! Grouping these suites into one crate cuts 11 separate compilations and full
//! `tty59-core` links down to one. `daemon_reap.rs` and `daemon_stop.rs` stay
//! separate binaries because each pins the process-wide `set_config_dir` lock.

#[cfg(unix)]
mod agent_hook_report;
mod cli;
mod client_lib;
#[cfg(unix)]
mod handoff;
#[cfg(unix)]
mod machine_tree;
#[cfg(unix)]
mod pane_history;
mod pane_send_input;
#[cfg(unix)]
mod remote_router;
#[cfg(unix)]
mod routed_pane;
mod scrollback_restore;
#[cfg(unix)]
mod stdio_conformance;
