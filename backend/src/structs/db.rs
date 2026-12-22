use diesel::{pg::Pg, prelude::*};
use utoipa::ToSchema;
use chrono::{DateTime, Utc};
use serde::{Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::schema::{admin_actions, disabled_services, users, refresh_tokens, oauth_connections, page_setups};

#[derive(Debug, Clone, Queryable, Selectable, Insertable, ToSchema)]
#[diesel(table_name = users)]
#[diesel(check_for_backend(Pg))]
pub struct User {
    pub id: Uuid,
    pub admin_level: bool,
    pub active: bool,
    pub mail: String,
    pub name: String,
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Queryable, Selectable, Serialize, ToSchema)]
#[diesel(table_name = crate::schema::users)]
#[diesel(check_for_backend(Pg))]
pub struct UserSummary {
    pub id: Uuid,
    pub admin_level: bool,
    pub active: bool,
    pub mail: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable, Serialize, ToSchema)]
#[diesel(table_name = page_setups)]
#[diesel(check_for_backend(Pg))]
pub struct PageSetup {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub config: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Queryable, Selectable, Serialize, ToSchema)]
#[diesel(table_name = page_setups)]
#[diesel(check_for_backend(Pg))]
pub struct PageSetupSummary {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable, Serialize, ToSchema)]
#[diesel(table_name = admin_actions)]
#[diesel(check_for_backend(Pg))]
pub struct AdminAction {
    pub id: Uuid,
    pub admin_id: Option<Uuid>,
    pub admin_mail: String,
    pub target_id: Option<Uuid>,
    pub target_mail: Option<String>,
    pub action: String,
    pub message: Option<String>,
    pub created_at: DateTime<Utc>,
    pub target_service: Option<String>,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable, Serialize, ToSchema)]
#[diesel(table_name = disabled_services)]
#[diesel(check_for_backend(Pg))]
pub struct DisabledService {
    pub name: String,
    pub disabled_by: Option<Uuid>,
    pub message: String,
    pub disabled_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable, ToSchema)]
#[diesel(table_name = refresh_tokens)]
#[diesel(check_for_backend(Pg))]
pub struct RefreshToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token_hash: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable, ToSchema)]
#[diesel(table_name = oauth_connections)]
#[diesel(check_for_backend(Pg))]
pub struct OauthConnections {
    pub id: Uuid,
    pub user_id: Uuid,
    pub provider: String,
    pub provider_user_id: String,
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: DateTime<Utc>,
    pub metadata: Value
}
