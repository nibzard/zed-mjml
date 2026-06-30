// SPIKE (throwaway): launch the locally-built mjml-lsp binary carrying the
// marker-pulse preview probe, instead of downloading a release asset. This file
// is reverted before any real PR; it exists only to test the trigger in Zed.
use zed_extension_api::{self as zed, Result};

/// Path to the debug binary produced by
/// `cargo build --manifest-path crates/mjml-lsp/Cargo.toml`.
const LOCAL_LSP_BINARY: &str =
    "/Users/nikola/dev/zed-mjml/crates/mjml-lsp/target/debug/mjml-lsp";

struct MjmlExtension;

impl zed::Extension for MjmlExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        Ok(zed::Command {
            command: LOCAL_LSP_BINARY.to_string(),
            args: vec!["--stdio".to_string()],
            env: Vec::default(),
        })
    }
}

zed::register_extension!(MjmlExtension);
