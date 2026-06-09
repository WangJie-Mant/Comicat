pub mod download;
pub mod help;
pub mod login;
pub mod ping;
pub mod search;

use crate::router::CommandRouter;

/// Register all command handlers with the router.
pub fn register_all(router: &mut CommandRouter) {
    login::register(router);
    search::register(router);
    download::register(router);
    help::register(router);
    ping::register(router);
}
