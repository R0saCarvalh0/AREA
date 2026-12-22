use chrono::Utc;
use diesel::{prelude::*, result::Error};
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use uuid::Uuid;

use crate::{
    schema::admin_actions,
    structs::db::{AdminAction, User},
};

pub async fn insert_admin_action(
    conn: &mut AsyncPgConnection,
    admin: &User,
    target: &User,
    action: &str,
    message: Option<String>,
) -> Result<AdminAction, Error> {
    let entry = AdminAction {
        id: Uuid::new_v4(),
        admin_id: Some(admin.id),
        admin_mail: admin.mail.clone(),
        target_id: Some(target.id),
        target_mail: Some(target.mail.clone()),
        action: action.to_string(),
        message,
        created_at: Utc::now(),
        target_service: None,
    };

    diesel::insert_into(admin_actions::table)
        .values(&entry)
        .execute(conn)
        .await?;
    Ok(entry)
}

pub async fn insert_service_action(
    conn: &mut AsyncPgConnection,
    admin: &User,
    service: &str,
    action: &str,
    message: Option<String>,
) -> Result<AdminAction, Error> {
    let entry = AdminAction {
        id: Uuid::new_v4(),
        admin_id: Some(admin.id),
        admin_mail: admin.mail.clone(),
        target_id: None,
        target_mail: None,
        action: action.to_string(),
        message,
        created_at: Utc::now(),
        target_service: Some(service.to_string()),
    };

    diesel::insert_into(admin_actions::table)
        .values(&entry)
        .execute(conn)
        .await?;
    Ok(entry)
}

pub async fn count_admin_actions(conn: &mut AsyncPgConnection) -> Result<i64, Error> {
    admin_actions::table
        .count()
        .get_result(conn)
        .await
}

pub async fn list_admin_actions(
    conn: &mut AsyncPgConnection,
    begin: i64,
    end: i64,
) -> Result<Vec<AdminAction>, Error> {
    admin_actions::table
        .order((admin_actions::created_at.desc(), admin_actions::id.asc()))
        .offset(begin)
        .limit(end - begin)
        .select(AdminAction::as_select())
        .load(conn)
        .await
}
