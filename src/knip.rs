use zed_extension_api::{self as zed, LanguageServerId, Result, serde_json, settings::LspSettings};

const PACKAGE_NAME: &str = "@knip/language-server";

struct KnipExtension;

impl zed::Extension for KnipExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        let lsp_settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree)?;

        Ok(Some(serde_json::json!({
          "knip": lsp_settings.initialization_options
        })))
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let version = zed::npm_package_latest_version(PACKAGE_NAME)?;
        let installed_version = zed::npm_package_installed_version(PACKAGE_NAME)?;
        if installed_version.as_deref() != Some(&version) {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );
            zed::npm_install_package(PACKAGE_NAME, &version)?;
        }

        let zed_extension_path =
            std::env::current_dir().map_err(|e| format!("failed to get current directory: {e}"))?;

        let server_path = format!(
            "{}/node_modules/{PACKAGE_NAME}/src/index.js",
            zed_extension_path.to_string_lossy()
        );

        Ok(zed::Command {
            command: zed::node_binary_path()?,
            args: vec![server_path, "--stdio".into()],
            env: Default::default(),
        })
    }
}

zed::register_extension!(KnipExtension);
