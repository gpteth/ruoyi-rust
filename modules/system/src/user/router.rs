use super::handler;
use crate::dept;
use axum::handler::Handler;
use axum::routing::{get, put};
use axum::Router;
use framework::state::AppState;
// 引入我们自定义的日志层和业务类型枚举
use monitor::operlog::{extractor::BusinessType, layer::LogLayer};
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/system/user/profile", get(handler::get_profile))
        .route("/system/user/profile/updatePwd", put(handler::update_pwd))
        .route("/system/user/deptTree", get(dept::handler::treeselect))
        .route("/system/user/list", get(handler::list))
        .route("/system/user/", get(handler::get_add_user_init_data))
        .route(
            "/system/user/:id",
            get(handler::get_detail).delete(handler::delete.layer(LogLayer::new("用户管理", BusinessType::Delete))),
        )
        .route(
            "/system/user",
            get(handler::get_add_user_init_data)
                .post(handler::add.layer(LogLayer::new("用户管理", BusinessType::Insert)))
                .put(handler::update.layer(LogLayer::new("用户管理", BusinessType::Update))),
        )
        .route(
            "/system/user/changeStatus",
            put(handler::change_status).layer(LogLayer::new("用户管理", BusinessType::Update)),
        )
        .route(
            "/system/user/resetPwd",
            put(handler::reset_pwd).layer(LogLayer::new("用户管理", BusinessType::Update)),
        )
}
