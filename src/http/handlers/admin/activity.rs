use crenspire_activitylog::Activity;
use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde_json::json;

use crate::present;

#[laravel::query]
pub struct Filters {
    #[validate(max_length(100))]
    log: Option<String>,
    #[validate(max_length(100))]
    search: Option<String>,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let log = filters.log.clone().filter(|s| !s.is_empty());
    let search = filters.search.clone().filter(|s| !s.trim().is_empty());

    let mut query = Activity::query();
    if let Some(log) = &log {
        query = query.in_log([log.as_str()]);
    }
    if let Some(search) = &search {
        query = query.filter(col("description").contains(search.as_str()));
    }

    let page = query.latest().into_builder()?.paginate::<Activity>(20).await?;
    let (total, per_page, current) = (page.total(), page.per_page(), page.current_page());
    let rows = present::activities(page.into_items()).await?;
    let activities = Paginator::new(rows, total, per_page, current);

    let logs: Vec<String> = db::table(crenspire_activitylog::TABLE)
        .distinct()
        .order_by("log_name")
        .pluck::<String>("log_name")
        .await?;

    Ok(inertia::render("admin/activity/index", props! {
        activities,
        logs,
        filters => json!({ "log": log, "search": search }),
    }))
}
