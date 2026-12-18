pub mod agent_launch;
#[allow(dead_code)]
mod agent_vision;
pub mod app;
pub mod assets;
pub(crate) mod clipboard_image;
pub mod code_editor;
pub mod dialog;
pub mod diff_list;
pub mod diff_overlay;
pub mod diff_rows;
pub mod document_column;
pub mod editor_session;
pub mod editor_text;
pub mod file_copy;
pub mod file_tree;
#[cfg(test)]
mod focus_ring_tests;
pub mod forwards;
pub mod github;
pub mod hints;
pub mod home;
#[allow(dead_code)]
pub mod host_ops;
#[allow(dead_code)]
pub mod host_registry;
pub mod i18n {
    pub use tty59_i18n::*;

    // Parallel tests in `tty59` call `set_locale` across threads; route them to
    // the thread-local override since `tty59-i18n` itself builds without `cfg(test)`.
    #[cfg(test)]
    pub fn set_locale(gui_language: &str) {
        tty59_i18n::set_thread_locale(gui_language);
    }
}
pub(crate) mod image_preview;
pub mod keymap;
pub mod local_link;
pub mod lsp;
pub mod machine_mirror;
pub(crate) mod markdown_mermaid;
pub mod notice;
#[cfg(test)]
pub(crate) mod paint_probe;
pub(crate) mod palette;
pub mod pane;
pub mod pane_drag;
pub mod panel_github;
pub mod panel_search;
pub mod path_display;
pub mod pending_pane;
pub mod perf;
pub mod prefill;
pub mod presets;
pub mod proc_usage;
pub mod prompt;
pub(crate) mod rem_scope;
pub mod remote_connect;
pub mod remote_workspace;
pub mod reorder;
pub mod right_panel;
pub mod rounding;
pub(crate) mod roving;
pub mod scm;
pub mod scrollbar;
pub mod search;
pub mod settings;
pub mod settings_window;
pub mod sftp;
pub mod sftp_host;
pub mod ssh_connect;
pub mod ssh_prompt;
pub mod switcher;
pub mod tab_selection;
pub mod tab_sidebar;
pub mod tab_strip;
pub(crate) mod text_elision;
pub mod theme;
pub mod tray;
pub mod tree_sync;
pub mod windows;
pub mod worktree_batch;
pub mod worktree_prompt;
pub(crate) mod zoom;

/// The two answers a confirmation dialog gets, arranged the way macOS arranges
/// them: the action on the right, where Return lands and where every other app
/// on the machine puts it, and the safe answer on the left, marked as the
/// cancel so it also answers Escape, Space and the initial keyboard focus.
///
/// gpui renders answer 0 rightmost, so the action goes first — `Ok(0)` is
/// "they meant it" and everything else, including a dropped channel, is "leave
/// it alone".
pub(crate) fn confirm_answers(action: &str, keep: &str) -> [gpui::PromptButton; 2] {
    [
        gpui::PromptButton::ok(action),
        gpui::PromptButton::cancel(keep),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_action_answers_return_and_the_safe_one_answers_escape() {
        // gpui hands answer 0 to the platform first, and both NSAlert and
        // TaskDialog draw that one on the right and give it Return. Reversing
        // these two puts Delete under the mouse where Cancel belongs.
        let [action, keep] = super::confirm_answers("Delete", "Cancel");
        assert_eq!(action.label(), "Delete");
        assert!(!action.is_cancel(), "answer 0 has to keep Return");
        assert_eq!(keep.label(), "Cancel");
        assert!(keep.is_cancel(), "only a cancel answer is given Escape");
    }
}
