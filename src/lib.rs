mod data;

use askama::Template;
use axum::{
    extract::Path,
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use data::{find_layer, Invariant, Layer, Pillar, Stat, INVARIANTS, LAYERS, PILLARS, STATS};
use tower_service::Service;
use worker::{event, Context, Env, HttpRequest, Result};

struct HtmlTemplate<T>(T);

impl<T> IntoResponse for HtmlTemplate<T>
where
    T: Template,
{
    fn into_response(self) -> Response {
        match self.0.render() {
            Ok(html) => Html(html).into_response(),
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Template rendering error: {err}"),
            )
                .into_response(),
        }
    }
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    pillars: &'static [Pillar],
    stats: &'static [Stat],
    invariants: &'static [Invariant],
    layers: &'static [Layer],
    layer: &'static Layer,
}

#[derive(Template)]
#[template(path = "partials/arch_explorer.html")]
struct ArchExplorerTemplate {
    layers: &'static [Layer],
    layer: &'static Layer,
}

#[derive(Template)]
#[template(path = "404.html")]
struct NotFoundTemplate;

async fn index_handler() -> impl IntoResponse {
    HtmlTemplate(IndexTemplate {
        pillars: PILLARS,
        stats: STATS,
        invariants: INVARIANTS,
        layers: LAYERS,
        layer: &LAYERS[0],
    })
}

async fn layer_partial_handler(Path(id): Path<u8>) -> impl IntoResponse {
    match find_layer(id) {
        Some(layer) => HtmlTemplate(ArchExplorerTemplate {
            layers: LAYERS,
            layer,
        })
        .into_response(),
        None => (StatusCode::NOT_FOUND, "Layer not found").into_response(),
    }
}

async fn health_handler() -> &'static str {
    "ok"
}

async fn not_found_handler() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, HtmlTemplate(NotFoundTemplate))
}

fn router() -> Router {
    Router::new()
        .route("/", get(index_handler))
        .route("/layers/{id}", get(layer_partial_handler))
        .route("/health", get(health_handler))
        .fallback(not_found_handler)
}

#[event(fetch)]
async fn fetch(
    req: HttpRequest,
    _env: Env,
    _ctx: Context,
) -> Result<axum::http::Response<axum::body::Body>> {
    let mut app = router();
    match app.call(req).await {
        Ok(res) => Ok(res),
        Err(err) => Ok(axum::http::Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(axum::body::Body::from(format!("Internal error: {err}")))
            .unwrap()),
    }
}
