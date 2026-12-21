use actix_web::{HttpRequest, HttpResponse, Responder, http::StatusCode, middleware::from_fn,
    web, get, patch, post};
use diesel_async::{AsyncConnection, scoped_futures::ScopedFutureExt};
use uuid::Uuid;

use crate::{
    api::helpers::admin_check,
    db::DbPool,
    services::manager::ServiceManager,
    queries::admin_actions::{count_admin_actions, insert_admin_action, list_admin_actions},
    queries::users::{
        active_user, block_user, find_user_by_id, is_user_active,
        is_user_admin, count_users, list_users, search_users
    },
    structs::{
        db::{AdminAction, UserSummary},
        requests::{
            BoolResponse, MessageResponse, IntResponse, RangeRequest, SwitchActiveRequest,
            UserRangeRequest, UserCountQuery, SearchUsersRequest,
        },
    },
    utils::http_err,
    middleware::{jwt_auth}
};

const BLOCK_MESSAGE_MAX_LEN: usize = 500;

#[utoipa::path(
    get,
    path = "/api/admin/is_admin/{id}",
    responses(
        (status = 200, description = "Is admin", content_type = "application/json", body = BoolResponse),
        (status = 401, description = "Invalid bearer token", content_type = "application/json", body = MessageResponse),
        (status = 403, description = "You are not an admin", content_type = "application/json", body = MessageResponse),
        (status = 404, description = "User not found", content_type = "application/json", body = MessageResponse),
        (status = 500, description = "Internal server error", content_type = "application/json", body = MessageResponse)
    )
)]
#[get("/is_admin/{id}")]
pub async fn is_admin(
    req: HttpRequest,
    id: web::Path<Uuid>,
    db: web::Data<DbPool>,
) -> impl Responder {
    let mut conn = match db.get().await {
        Ok(conn) => conn,
        Err(_) => return http_err(StatusCode::INTERNAL_SERVER_ERROR, "Failed to connect to database"),
    };

    if let Err(err) = admin_check(&req, &mut conn).await {
        return err;
    }

    return match find_user_by_id(&mut conn, *id).await {
        Ok(Some(_)) => {
            match is_user_admin(&mut conn, *id).await {
                Ok(true) => HttpResponse::Ok().json(BoolResponse { value: true }),
                Ok(false) => HttpResponse::Ok().json(BoolResponse { value: false }),
                Err(_) => http_err(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
            }
        },
        Ok(None) => http_err(StatusCode::NOT_FOUND, "User not found"),
        Err(_) => http_err(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
    };
}

#[utoipa::path(
    get,
    path = "/api/admin/is_active/{id}",
    responses(
        (status = 200, description = "Is active", content_type = "application/json", body = BoolResponse),
        (status = 401, description = "Invalid bearer token", content_type = "application/json", body = MessageResponse),
        (status = 403, description = "You are not an admin", content_type = "application/json", body = MessageResponse),
        (status = 404, description = "User not found", content_type = "application/json", body = MessageResponse),
        (status = 500, description = "Internal server error", content_type = "application/json", body = MessageResponse)
    )
)]
#[get("/is_active/{id}")]
pub async fn is_active(
    req: HttpRequest,
    id: web::Path<Uuid>,
    db: web::Data<DbPool>,
) -> impl Responder {
    let mut conn = match db.get().await {
        Ok(conn) => conn,
        Err(_) => return http_err(StatusCode::INTERNAL_SERVER_ERROR, "Failed to connect to database"),
    };

    if let Err(err) = admin_check(&req, &mut conn).await {
        return err;
    }

    return match find_user_by_id(&mut conn, *id).await {
        Ok(Some(_)) => {
            match is_user_active(&mut conn, *id).await {
                Ok(true) => HttpResponse::Ok().json(BoolResponse { value: true }),
                Ok(false) => HttpResponse::Ok().json(BoolResponse { value: false }),
                Err(_) => http_err(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
            }
        },
        Ok(None) => http_err(StatusCode::NOT_FOUND, "User not found"),
        Err(_) => http_err(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
    };
}

#[utoipa::path(
    patch,
    path = "/api/admin/switch_active/{id}",
    request_body = SwitchActiveRequest,
    responses(
        (status = 200, description = "Active switch successfully", content_type = "application/json", body = MessageResponse),
        (status = 400, description = "Missing or too long message, or own account", content_type = "application/json", body = MessageResponse),
        (status = 401, description = "Invalid bearer token", content_type = "application/json", body = MessageResponse),
        (status = 403, description = "You are not an admin", content_type = "application/json", body = MessageResponse),
        (status = 404, description = "User not found", content_type = "application/json", body = MessageResponse),
        (status = 500, description = "Internal server error", content_type = "application/json", body = MessageResponse)
    ),
    security(("bearer_auth" = []))
)]
#[patch("/switch_active/{id}")]
pub async fn switch_active(
    req: HttpRequest,
    id: web::Path<Uuid>,
    body: Option<web::Json<SwitchActiveRequest>>,
    db: web::Data<DbPool>,
    manager: web::Data<ServiceManager>,
) -> impl Responder {
    let mut conn = match db.get().await {
        Ok(conn) => conn,
        Err(_) => return http_err(StatusCode::INTERNAL_SERVER_ERROR, "Failed to connect to database"),
    };

    let admin_token = match admin_check(&req, &mut conn).await {
        Ok(token) => token,
        Err(err) => return err,
    };

    let admin = match find_user_by_id(&mut conn, admin_token.user_id).await {
        Ok(Some(user)) => user,
        Ok(None) => return http_err(StatusCode::NOT_FOUND, "User not found"),
        Err(_) => return http_err(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
    };

    let target = match find_user_by_id(&mut conn, *id).await {
        Ok(Some(user)) => user,
        Ok(None) => return http_err(StatusCode::NOT_FOUND, "User not found"),
        Err(_) => return http_err(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
    };

    let message = body
        .map(|body| body.into_inner().message.unwrap_or_default().trim().to_string())
        .filter(|message| !message.is_empty());

    if message.as_ref().is_some_and(|message| message.chars().count() > BLOCK_MESSAGE_MAX_LEN) {
        return http_err(StatusCode::BAD_REQUEST, "Message is too long");
    }

    if target.active {
        if target.id == admin.id {
            return http_err(StatusCode::BAD_REQUEST, "You cannot block your own account");
        }
        if message.is_none() {
            return http_err(StatusCode::BAD_REQUEST, "A message is required to block a user");
        }
    }

    let block = target.active;
    let action = if block { "block" } else { "unblock" };
    let admin_ref = &admin;
    let target_ref = &target;
    let result = conn.transaction::<_, diesel::result::Error, _>(|conn| async move {
        if block {
            block_user(conn, target_ref.id).await?;
        } else {
            active_user(conn, target_ref.id).await?;
        }
        insert_admin_action(conn, admin_ref, target_ref, action, message).await?;
        Ok(())
    }.scope_boxed()).await;

    if result.is_err() {
        return http_err(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error");
    }

    if block {
        manager.deactivate_user(target.id);
        HttpResponse::Ok().json(MessageResponse { message: "User blocked successfully".to_string() })
    } else {
        HttpResponse::Ok().json(MessageResponse { message: "User activated successfully".to_string() })
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/users/count",
    params(UserCountQuery),
    responses(
        (status = 200, description = "Successfuly retrieve users", content_type = "application/json", body = IntResponse),
        (status = 400, description = "Invalid user range", content_type = "application/json", body = MessageResponse),
        (status = 401, description = "Invalid bearer token", content_type = "application/json", body = MessageResponse),
        (status = 403, description = "You are not an admin", content_type = "application/json", body = MessageResponse),
        (status = 500, description = "Internal server error", content_type = "application/json", body = MessageResponse)
    )
)]

#[get("/count")]
pub async fn users_count(
    req: HttpRequest,
    query: web::Query<UserCountQuery>,
    db: web::Data<DbPool>,
) -> impl Responder {
    let mut conn = match db.get().await {
        Ok(conn) => conn,
        Err(_) => return http_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to connect to database",
        ),
    };

    if let Err(err) = admin_check(&req, &mut conn).await {
        return err;
    }

    match count_users(&mut conn, query.active).await {
        Ok(count) => HttpResponse::Ok().json(IntResponse { value: count }),
        Err(_) => http_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Internal server error",
        ),
    }
}

#[utoipa::path(
    post,
    path = "/api/admin/users/list",
    request_body = UserRangeRequest,
    responses(
        (status = 200, description = "Successfuly retrieve users", content_type = "application/json", body = Vec<UserSummary>),
        (status = 400, description = "Invalid user range", content_type = "application/json", body = MessageResponse),
        (status = 401, description = "Invalid bearer token", content_type = "application/json", body = MessageResponse),
        (status = 403, description = "You are not an admin", content_type = "application/json", body = MessageResponse),
        (status = 500, description = "Internal server error", content_type = "application/json", body = MessageResponse)
    )
)]
#[post("/list")]
pub async fn users_list(
    req: HttpRequest,
    body: web::Json<UserRangeRequest>,
    db: web::Data<DbPool>,
) -> impl Responder {
    let mut conn = match db.get().await {
        Ok(conn) => conn,
        Err(_) => return http_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to connect to database",
        ),
    };

    if let Err(err) = admin_check(&req, &mut conn).await {
        return err;
    }

    if body.begin < 0 || body.end <= body.begin {
        return http_err(
            StatusCode::BAD_REQUEST,
            "Invalid user range",
        );
    }

    match list_users(&mut conn, body.begin, body.end, body.active).await {
        Ok(users) => HttpResponse::Ok().json(users),
        Err(_) => http_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Internal server error",
        ),
    }
}

#[utoipa::path(
    post,
    path = "/api/admin/users/search",
    request_body = SearchUsersRequest,
    responses(
        (status = 200, description = "Successfuly retrieve users", content_type = "application/json", body = Vec<UserSummary>),
        (status = 400, description = "Invalid user range", content_type = "application/json", body = MessageResponse),
        (status = 401, description = "Invalid bearer token", content_type = "application/json", body = MessageResponse),
        (status = 403, description = "You are not an admin", content_type = "application/json", body = MessageResponse),
        (status = 500, description = "Internal server error", content_type = "application/json", body = MessageResponse)
    )
)]
#[post("/search")]
pub async fn users_search(
    req: HttpRequest,
    body: web::Json<SearchUsersRequest>,
    db: web::Data<DbPool>,
) -> impl Responder {
    let mut conn = match db.get().await {
        Ok(conn) => conn,
        Err(_) => return http_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to connect to database",
        ),
    };

    if let Err(err) = admin_check(&req, &mut conn).await {
        return err;
    }

    match search_users(&mut conn, body.search.clone(), body.limit, body.active).await {
        Ok(users) => HttpResponse::Ok().json(users),
        Err(_) => http_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Internal server error",
        ),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/actions/count",
    responses(
        (status = 200, description = "Number of recorded admin actions", content_type = "application/json", body = IntResponse),
        (status = 401, description = "Invalid bearer token", content_type = "application/json", body = MessageResponse),
        (status = 403, description = "You are not an admin", content_type = "application/json", body = MessageResponse),
        (status = 500, description = "Internal server error", content_type = "application/json", body = MessageResponse)
    ),
    security(("bearer_auth" = []))
)]
#[get("/count")]
pub async fn actions_count(
    req: HttpRequest,
    db: web::Data<DbPool>,
) -> impl Responder {
    let mut conn = match db.get().await {
        Ok(conn) => conn,
        Err(_) => return http_err(StatusCode::INTERNAL_SERVER_ERROR, "Failed to connect to database"),
    };

    if let Err(err) = admin_check(&req, &mut conn).await {
        return err;
    }

    match count_admin_actions(&mut conn).await {
        Ok(count) => HttpResponse::Ok().json(IntResponse { value: count }),
        Err(_) => http_err(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
    }
}

#[utoipa::path(
    post,
    path = "/api/admin/actions/list",
    request_body = RangeRequest,
    responses(
        (status = 200, description = "Admin actions, most recent first", content_type = "application/json", body = Vec<AdminAction>),
        (status = 400, description = "Invalid range", content_type = "application/json", body = MessageResponse),
        (status = 401, description = "Invalid bearer token", content_type = "application/json", body = MessageResponse),
        (status = 403, description = "You are not an admin", content_type = "application/json", body = MessageResponse),
        (status = 500, description = "Internal server error", content_type = "application/json", body = MessageResponse)
    ),
    security(("bearer_auth" = []))
)]
#[post("/list")]
pub async fn actions_list(
    req: HttpRequest,
    body: web::Json<RangeRequest>,
    db: web::Data<DbPool>,
) -> impl Responder {
    let mut conn = match db.get().await {
        Ok(conn) => conn,
        Err(_) => return http_err(StatusCode::INTERNAL_SERVER_ERROR, "Failed to connect to database"),
    };

    if let Err(err) = admin_check(&req, &mut conn).await {
        return err;
    }

    if body.begin < 0 || body.end <= body.begin {
        return http_err(StatusCode::BAD_REQUEST, "Invalid range");
    }

    match list_admin_actions(&mut conn, body.begin, body.end).await {
        Ok(actions) => HttpResponse::Ok().json(actions),
        Err(_) => http_err(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
    }
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/admin")
            .wrap(from_fn(jwt_auth))
            .service(is_admin)
            .service(is_active)
            .service(switch_active)
            .service(web::scope("/users")
                .service(users_count)
                .service(users_list)
                .service(users_search)
        )
            .service(web::scope("/actions")
                .service(actions_count)
                .service(actions_list)
        )
    ); 
}
