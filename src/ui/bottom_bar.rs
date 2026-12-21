use crate::commander_ui::keys;
use crate::app::{ActivePane, App};
use ratatui::{layout::Rect, Frame};

pub fn draw_bottom_bar(f: &mut Frame, area: Rect, app: &App) {
    let f_keys = match app.active_pane {
        ActivePane::Left => {
            let is_installed = app
                .filtered_local_pkgs()
                .get(app.local_cursor)
                .map(|p| p.is_installed)
                .unwrap_or(false);
            let is_locked = app
                .filtered_local_pkgs()
                .get(app.local_cursor)
                .map(|p| app.locked_pkgs.contains(&p.name))
                .unwrap_or(false);

            let enter_label = if is_installed { "Uninstall" } else { "Install" };
            let lock_label = if is_locked { "Unlock" } else { "Lock" };

            vec![
                (keys::label(keys::HELP), "Help"),
                ("Enter", enter_label),
                (keys::label(keys::ACTION), "Rebuild"),
                (keys::label(keys::VIEW), "QuickView"),
                (keys::label(keys::LOCK), lock_label),
                (keys::label(keys::UPGRADE), "UpdAll"),
                (keys::label(keys::REFRESH), "CheckUpd"),
                (keys::label(keys::MAINTENANCE), "CleanCache"),
                (keys::label(keys::REMOVE_OR_ABORT), "DelRepo"),
                (keys::label(keys::QUIT), "Quit"),
            ]
        }
        ActivePane::Right => vec![
            (keys::label(keys::HELP), "Help"),
            ("Enter", "Build&Repo"),
            (keys::label(keys::ACTION), "Build&Repo"),
            (keys::label(keys::VIEW), "QuickView"),
            (keys::label(keys::UPGRADE), "UpdAll"),
            (keys::label(keys::REFRESH), "CheckUpd"),
            (keys::label(keys::QUIT), "Quit"),
        ],
    };

    crate::commander_ui::draw_shortcuts(f, area, &f_keys, false);
}
