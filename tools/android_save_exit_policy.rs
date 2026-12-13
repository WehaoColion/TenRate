//! State policy for the two-stage Android editor exit: dismiss IME, then leave editor.
pub fn should_send_editor_exit_back(is_parent: bool, editor_visible: bool, back_sent: bool) -> bool {
    !is_parent && editor_visible && !back_sent
}

pub fn keyboard_dismissal_recorded(trace: &str) -> bool {
    trace.lines().any(|line| line.contains("NoteSaveLatency: phase=document_keyboard_dismissed"))
}

#[cfg(test)]
mod tests {
    use super::keyboard_dismissal_recorded;

    #[test]
    fn only_the_app_keyboard_dismissal_receipt_advances_exit() {
        assert!(keyboard_dismissal_recorded(
            "12-13 I NoteSaveLatency: phase=document_keyboard_dismissed"
        ));
        assert!(!keyboard_dismissal_recorded(
            "12-13 I NoteSaveLatency: phase=sqlite_receipt mirrors=queued"
        ));
    }
}
