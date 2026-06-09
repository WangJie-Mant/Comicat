use std::sync::Arc;

use crate::bot::dispatcher::ActionDispatcher;
use crate::bot::reader::IncomingPacket;
use crate::bot::registry::ActionRegistry;
use crate::bot::writer::WsWriterHandle;
use crate::router::CommandRouter;
use crate::services::config_service::ConfigService;
use crate::services::download_service::DownloadService;
use crate::services::jm_service::JmService;
use crate::session::manager::UserManager;

/// Shared application context.
///
/// All command handlers receive `Arc<AppContext>`.
pub struct AppContext {
    /// Per-user config management.
    pub config_service: Arc<ConfigService>,

    /// JM comic API service.
    pub jm_service: Arc<JmService>,

    /// Download → PDF → upload orchestrator.
    pub download_service: Arc<DownloadService>,

    /// Action dispatcher — send messages/files via NapCat.
    pub dispatcher: ActionDispatcher,

    /// NapCat action registry.
    pub action_registry: Arc<ActionRegistry>,

    /// Command router.
    pub command_router: Arc<CommandRouter>,

    /// User session manager with caching.
    pub user_manager: Arc<UserManager>,

    /// Handle to resolve incoming responses (used by event loop).
    pub writer_handle: WsWriterHandle,
}

impl AppContext {
    /// Build the full application context.
    pub async fn new(
        dispatcher: ActionDispatcher,
        writer_handle: WsWriterHandle,
        jm_service: Arc<JmService>,
        config_service: Arc<ConfigService>,
        user_manager: Arc<UserManager>,
    ) -> Self {
        let download_service = Arc::new(DownloadService::new(
            jm_service.clone(),
            dispatcher.clone(),
        ));

        let mut command_router = CommandRouter::new();
        crate::commands::register_all(&mut command_router);

        Self {
            config_service,
            jm_service,
            download_service,
            dispatcher,
            action_registry: Arc::new(ActionRegistry::new()),
            command_router: Arc::new(command_router),
            user_manager,
            writer_handle,
        }
    }
}
