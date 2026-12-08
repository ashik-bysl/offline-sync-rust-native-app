use slint::{ComponentHandle, SharedString};

use crate::{
    MainWindow,
    domain::services::{auth_service, profile_service::ProfileService},
    presentation::view_models::{
        dashboard_view_model::DashboardViewModel,
        profile_view_model::ProfileViewModel,
    },
    infrastructure::logging,
};

pub struct MainController;

impl MainController {
    pub fn attach(window: &MainWindow, profile_service: ProfileService) {
        // Populate the initial UI state from the domain layer.
        if let Some(user) = profile_service.current_profile() {
            let profile = ProfileViewModel::from(user);
            window.set_display_name(profile.display_name.into());
            window.set_email(profile.email.into());
            window.set_notifications_enabled(profile.notifications_enabled);
        }

        let dashboard = DashboardViewModel::default();
        window.set_active_projects(dashboard.active_projects);
        window.set_pending_tasks(dashboard.pending_tasks);
        window.set_completed_tasks(dashboard.completed_tasks);

        let weak_window = window.as_weak();
        window.on_login_requested(move || {
            let Some(ui) = weak_window.upgrade() else {
                return;
            };

            match auth_service::validate_sign_in(&ui.get_user_identifier(), &ui.get_password()) {
                Ok(()) => {
                    ui.set_password(SharedString::default());
                    ui.set_auth_message(SharedString::default());
                    ui.set_signed_in(true);
                    ui.set_status_message("Signed in (demo: credentials not verified)".into());
                    logging::info("Demo sign-in accepted");
                }
                Err(error) => ui.set_auth_message(error.to_string().into()),
            }
        });

        let weak_window = window.as_weak();
        window.on_create_new_account_requested(move || {
            if let Some(ui) = weak_window.upgrade() {
                ui.set_auth_message("Sign up is not available yet".into());
            }
        });

        let weak_window = window.as_weak();
        window.on_navigation_requested(move |page: SharedString| {
            let page_name = page.to_string();
            if let Some(ui) = weak_window.upgrade() {
                ui.set_current_page(page);
                ui.set_status_message(format!("Opened {page_name}").into());
            }
        });

        let save_service = profile_service.clone();
        let weak_window = window.as_weak();
        window.on_save_settings(move |display_name: SharedString, notifications_enabled: bool| {
            let requested_name = display_name.to_string();

            match save_service.update_profile(&requested_name, notifications_enabled) {
                Ok(user) => {
                    let profile = ProfileViewModel::from(user);
                    if let Some(ui) = weak_window.upgrade() {
                        ui.set_display_name(profile.display_name.into());
                        ui.set_email(profile.email.into());
                        ui.set_notifications_enabled(profile.notifications_enabled);
                        ui.set_status_message("Settings saved successfully".into());
                    }
                    logging::info("Profile settings updated");
                }
                Err(error) => {
                    if let Some(ui) = weak_window.upgrade() {
                        ui.set_status_message(error.to_string().into());
                    }
                    logging::error(format!("Could not save settings: {error}"));
                }
            }
        });

        let weak_window = window.as_weak();
        window.on_confirm_action(move || {
            if let Some(ui) = weak_window.upgrade() {
                ui.set_status_message("Sample report action confirmed".into());
            }
            logging::info("Sample report action confirmed");
        });
    }
}
