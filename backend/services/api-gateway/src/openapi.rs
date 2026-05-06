use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Api Gateway", 
        // description = "", 
        // version = "", 
    ),
    // servers(
    //     (url = "http://localhost:8002", description = "Local server"),
    // ),
    // tags(
    //     (name = "transaction", description = "Transaction endpoints"),
    //     (name = "rate", description = "Rate endpoints"),
    //     (name = "corridor", description = "Corridor endpoints"),
    //     (name = "file", description = "File endpoints"),
    //     (name = "dropdown", description = "Dropdown endpoints"),
    // ),
    // components(
    //     schemas(),
    // ),
    paths(
        crate::routes::me::get_me,
        crate::routes::auth::register,
        crate::routes::auth::login,
        crate::routes::auth::logout,
        crate::routes::wallet::get_balance,
        crate::routes::transaction::create_p2p_transfer,
        crate::routes::transaction::top_up,
    ),
)]
pub struct ApiGatewayOpenApi;
