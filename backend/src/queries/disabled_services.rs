use chrono::Utc;
use diesel::{prelude::*, result::Error};
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use uuid::Uuid;

use crate::{schema::disabled_services, structs::db::DisabledService};

pub async fn list_disabled_services(conn: &mut AsyncPgConnection) -> Result<Vec<DisabledService>, Error> {
    disabled_services::table
        .order(disabled_services::name.asc())
        .select(DisabledService::as_select())
        .load(conn)
        .await
}

pub async fn find_disabled_service(conn: &mut AsyncPgConnection, name: &str) -> Result<Option<DisabledService>, Error> {
    disabled_services::table
        .find(name)
        .select(DisabledService::as_select())
        .first(conn)
        .await
        .optional()
}

pub async fn disable_service(
    conn: &mut AsyncPgConnection,
    name: &str,
    admin_id: Uuid,
    message: String,
) -> Result<(), Error> {
    diesel::insert_into(disabled_services::table)
        .values(&DisabledService {
            name: name.to_string(),
            disabled_by: Some(admin_id),
            message,
            disabled_at: Utc::now(),
        })
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn enable_service(conn: &mut AsyncPgConnection, name: &str) -> Result<(), Error> {
    diesel::delete(disabled_services::table.find(name))
        .execute(conn)
        .await?;
    Ok(())
}
