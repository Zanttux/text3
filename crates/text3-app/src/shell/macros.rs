//! Saved macros (part of #772).

use super::*;

impl Shell {
    /// Save the recorded macro as `name`, replacing one with that name.
    /// The file is re-read first so macros saved by another window are
    /// kept.
    pub(super) fn save_macro(&mut self, name: &str) {
        let mut store = match &self.settings_dir {
            Some(dir) => MacroStore::load(dir),
            None => self.saved_macros.clone(),
        };
        let msg = match store.insert(name, &self.macro_cmds) {
            Ok(name) => match self.write_macros(store) {
                Ok(()) => Ok(self.t("macro-saved", &[("name", name.into())])),
                Err(e) => Err(e),
            },
            Err(MacroError::Empty) => Err(self.t("macro-save-empty", &[])),
            Err(MacroError::InvalidName) => Err(self.t(
                "macro-name-invalid",
                &[("max", (text3_app::macros::NAME_MAX as i64).into())],
            )),
            Err(MacroError::TooLarge) => Err(self.t("macro-save-too-large", &[])),
            Err(MacroError::Full) => Err(self.t(
                "macro-save-full",
                &[("max", (text3_app::macros::MAX_MACROS as i64).into())],
            )),
        };
        self.status = Some(match msg {
            Ok(m) => (m, false),
            Err(m) => (m, true),
        });
    }

    /// Store `store` as the saved macros and write it to the config folder;
    /// the localized error message on failure.
    pub(super) fn write_macros(&mut self, store: MacroStore) -> Result<(), String> {
        if let Some(dir) = &self.settings_dir
            && let Err(e) = store.save(dir)
        {
            return Err(self.t("macro-save-failed", &[("error", e.to_string().into())]));
        }
        self.saved_macros = store;
        Ok(())
    }

    /// Play a saved macro at the cursor as one undo step. It also becomes
    /// the macro Play Macro repeats.
    pub(super) fn play_saved_macro(&mut self, name: &str) {
        let Some(m) = self.saved_macros.get(name) else {
            return;
        };
        let cmds = m.steps.clone();
        self.editor_mut().play(&cmds);
        self.report_refusal();
        self.macro_cmds = cmds;
        let id = self.ws.active().id;
        self.active_view(id).reveal();
    }

    pub(super) fn delete_saved_macro(&mut self, name: &str) {
        let mut store = match &self.settings_dir {
            Some(dir) => MacroStore::load(dir),
            None => self.saved_macros.clone(),
        };
        store.remove(name);
        self.status = Some(match self.write_macros(store) {
            Ok(()) => (self.t("macro-deleted", &[("name", name.into())]), false),
            Err(m) => (m, true),
        });
    }
}
