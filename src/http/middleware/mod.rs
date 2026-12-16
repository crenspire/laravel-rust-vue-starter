mod handle_inertia_requests;

use crenspire_permission::HasRoles;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::models::User;
use crate::models::access::PERMISSION_INSIGHT_VIEW;

/// Marks a request whose user may open the Insight dashboard. Insight's gate reads the mark,
/// because the gate itself can't query the database.
#[derive(Debug, Clone, Copy)]
pub struct InsightAccess;

#[middleware]
pub async fn mark_insight_access(mut request: Request, next: Next) -> laravel::Result<Response> {
    if request.uri().path().starts_with("/insight") {
        let user: Option<User> = request.user().await?;
        if let Some(user) = user {
            if user.has_permission_to(PERMISSION_INSIGHT_VIEW).await? {
                request.extensions_mut().insert(InsightAccess);
            }
        }
    }

    Ok(next.run(request).await)
}
