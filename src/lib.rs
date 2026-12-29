//! id_vmem (binary `vmem`): agent memory recalled on demand.
//!
//! The source is Voltaic on id_effect:
//! - `src/memory.vlt`: one memory file and a directory of them (pure).
//! - `src/recall.vlt`, `src/lint.vlt`, `src/remember.vlt`: the decisions (pure).
//! - `src/cli.vlt`, `src/tools.vlt`, `src/mcp.vlt`, `src/hook.vlt`: the command
//!   line, the tools, the MCP wire and the prompt hook (pure).
//! - `src/ports.vlt`: the capabilities: stdout, stderr, stdin, the exit status,
//!   the memory directory and the clock.
//! - `src/app.vlt`: the program over the capabilities, tested on in-memory ones.
//! - `src/live.vlt`: the real capabilities and the entry point.
//!
//! `build.rs` compiles them into `OUT_DIR`, and these `include!`s are the only Rust in the library.

// Lints on the shape of Voltaic's emitted Rust, not on decisions in the source.
#![allow(
    clippy::collapsible_if,
    clippy::collapsible_else_if,
    clippy::needless_borrow,
    clippy::needless_borrows_for_generic_args,
    clippy::needless_return,
    clippy::no_effect,
    clippy::question_mark,
    clippy::redundant_closure,
    clippy::redundant_pattern_matching,
    clippy::unused_unit,
    clippy::while_let_on_iterator
)]

macro_rules! voltaic {
    ($($name:ident),*) => {$(
        pub mod $name {
            include!(concat!(env!("OUT_DIR"), "/", stringify!($name), ".rs"));
        }
    )*};
}

voltaic!(
    cli, memory, recall, lint, remember, tools, mcp, hook, ports, app, live
);
