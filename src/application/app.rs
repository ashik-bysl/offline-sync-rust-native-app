use std::rc::Rc;

use slint::ComponentHandle;

use crate::{
    MainWindow,
    domain::{
        entities::user::User,
        services::profile_service::ProfileService,
    },
    infrastructure::{
        http::client::ApiClient,
        logging,
        persistence::in_memory_user_repository::InMemoryUserRepository,
    },
    presentation::controllers::main_controller::MainController,
    shared::config::AppConfig,
};

pub struct App {
    window: MainWindow,
    // Retained here so the API client can be injected into application services later.
    _api_client: ApiClient,
}

impl App {
    pub fn new() -> Result<Self, slint::PlatformError> {
        let config = AppConfig::from_env();
        config.validate().expect("Invalid APP_API_BASE_URL configuration");
        logging::info(format!("Application configured for API: {}", config.api_base_url));

        let initial_user = User {
            id: 1,
            display_name: "Alex Morgan".to_owned(),
            email: "alex@example.com".to_owned(),
            notifications_enabled: true,
        };

        let user_repository = Rc::new(InMemoryUserRepository::new(initial_user));
        let profile_service = ProfileService::new(user_repository);

        let window = MainWindow::new()?;
        MainController::attach(&window, profile_service);

        let api_client = ApiClient::new(config.api_base_url);
        logging::info(format!("Health endpoint: {}", api_client.endpoint("health")));

        Ok(Self {
            window,
            _api_client: api_client,
        })
    }

    pub fn run(self) -> Result<(), slint::PlatformError> {
        self.window.run()
    }
}
