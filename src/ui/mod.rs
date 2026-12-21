pub mod bottom_bar;
pub mod dialogs;
pub mod panes;

use crate::app::App;
use dialogs::*;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    Frame,
};

pub fn draw_ui(f: &mut Frame, app: &App) {
    if let Some(batch) = &app.batch_progress {
        let rows: Vec<_> = batch.rows.iter().enumerate().map(|(index, (name, state))| {
            let active = index == batch.active;
            let percent = if active && matches!(state, crate::app::BatchStatus::Building | crate::app::BatchStatus::Installing) {
                app.progress.as_ref().map(|progress| progress.percent)
            } else { None };
            crate::commander_ui::OperationRow {
                name, percent, status: state.label(), failed: state.failed(), complete: state.complete(),
            }
        }).collect();
        let complete = rows.iter().filter(|row| row.complete).count();
        let failed = rows.iter().filter(|row| row.failed).count();
        let processed = complete + failed;
        let total = rows.len();
        let label = format!("Processed: {processed}/{total}");
        let summary = if batch.rows.get(batch.active).is_some_and(|(_, state)| *state == crate::app::BatchStatus::Building) {
            format!("Succeeded: {complete}    Failed: {failed}    Esc aborts current build")
        } else { format!("Succeeded: {complete}    Failed: {failed}") };
        let percent = if total == 0 { None } else { Some((processed.saturating_mul(100) / total) as u16) };
        let status = app.progress.as_ref().map(|progress| progress.step.as_str()).unwrap_or("");
        crate::commander_ui::draw_operation_progress(f, "Arch Repo Commander: AUR Updates",
            &label, percent, &rows, Some(batch.active), status, &summary);
        return;
    }
    if let Some(crate::app::Modal::Confirm(diag)) = &app.modal {
        if let ConfirmAction::UpdateAll(targets) = &diag.action {
            let rows: Vec<_> = targets.iter().map(|name| {
                let package = app.local_pkgs.iter().find(|pkg| &pkg.name == name);
                crate::commander_ui::UpgradeRow {
                    name, current: package.map(|pkg| pkg.version.as_str()),
                    target: package.and_then(|pkg| pkg.aur_update.as_deref()).unwrap_or("Unknown"),
                    download_bytes: None, new_dependency: false,
                }
            }).collect();
            let summary = format!("{} AUR builds | Source size and dependencies unknown", rows.len());
            let labels: Vec<_> = diag.button_labels.iter().map(String::as_str).collect();
            crate::commander_ui::draw_upgrade_review(f, "AUR Updates", &rows,
                app.update_cursor, &summary, "Repo version", &labels, diag.selected_button);
            return;
        }
    }
    let size = f.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(size);

    let pane_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[0]);

    panes::draw_panes(f, pane_chunks[0], pane_chunks[1], app);
    bottom_bar::draw_bottom_bar(f, chunks[1], app);

    if let Some(ref modal) = app.modal {
        match modal {
            crate::app::Modal::Confirm(diag) => draw_confirmation_dialog(f, diag),
            crate::app::Modal::Help => draw_help_dialog(f),
            crate::app::Modal::Message(msg) => draw_message_dialog(f, msg),
        }
    } else if let Some(ref prog) = app.progress {
        draw_progress_dialog(f, prog);
    }
}
