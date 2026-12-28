use std::{collections::BTreeSet, path::Path as FilePath, sync::Arc};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, put},
};
use chrono::NaiveDate;
use habit_at::HabitStore;
use serde::Deserialize;
use tower_http::services::ServeDir;

fn app(store: Arc<HabitStore>, web_dir: impl AsRef<FilePath>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/exercise", get(exercise_days))
        .route("/api/exercise/{date}", put(set_exercised))
        .fallback_service(ServeDir::new(web_dir))
        .with_state(store)
}

async fn health() -> &'static str {
    "ok"
}

async fn exercise_days(
    State(store): State<Arc<HabitStore>>,
) -> Result<Json<BTreeSet<NaiveDate>>, StatusCode> {
    store
        .exercise_days()
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[derive(Deserialize)]
struct ExerciseUpdate {
    exercised: bool,
}

async fn set_exercised(
    State(store): State<Arc<HabitStore>>,
    Path(date): Path<NaiveDate>,
    Json(update): Json<ExerciseUpdate>,
) -> Result<StatusCode, StatusCode> {
    store
        .set_exercised(date, update.exercised)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::NO_CONTENT)
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let path = std::env::var_os("HABIT_DATA_PATH")
        .filter(|path| !path.is_empty())
        .ok_or_else(|| std::io::Error::other("HABIT_DATA_PATH must be set"))?;
    let address =
        std::env::var("HABIT_LISTEN_ADDR").unwrap_or_else(|_| "127.0.0.1:3141".to_owned());
    let listener = tokio::net::TcpListener::bind(&address).await?;
    axum::serve(listener, app(Arc::new(HabitStore::new(path)), "web/dist")).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_returns_ok() {
        let dir = tempfile::tempdir().unwrap();
        let response = app(
            Arc::new(HabitStore::new(dir.path().join("habits.json"))),
            dir.path().join("web"),
        )
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn exercise_can_be_recorded_and_removed() {
        let dir = tempfile::tempdir().unwrap();
        let app = app(
            Arc::new(HabitStore::new(dir.path().join("habits.json"))),
            dir.path().join("web"),
        );
        for exercised in [true, false] {
            let request = Request::put("/api/exercise/2027-01-01")
                .header("content-type", "application/json")
                .body(Body::from(format!(r#"{{"exercised":{exercised}}}"#)))
                .unwrap();
            let response = app.clone().oneshot(request).await.unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT);
            let response = app
                .clone()
                .oneshot(Request::get("/api/exercise").body(Body::empty()).unwrap())
                .await
                .unwrap();
            let body = to_bytes(response.into_body(), 1024).await.unwrap();
            let dates: Vec<String> = serde_json::from_slice(&body).unwrap();
            assert_eq!(dates.len(), usize::from(exercised));
            if exercised {
                assert_eq!(dates[0], "2027-01-01");
            }
        }
    }

    #[tokio::test]
    async fn rejects_invalid_dates() {
        let dir = tempfile::tempdir().unwrap();
        let app = app(
            Arc::new(HabitStore::new(dir.path().join("habits.json"))),
            dir.path().join("web"),
        );
        let request = Request::put("/api/exercise/2027-02-30")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"exercised":true}"#))
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn reports_storage_failures() {
        let dir = tempfile::tempdir().unwrap();
        let app = app(
            Arc::new(HabitStore::new(
                dir.path().join("missing").join("habits.json"),
            )),
            dir.path().join("web"),
        );
        let request = Request::put("/api/exercise/2027-01-01")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"exercised":true}"#))
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn serves_frontend_and_preserves_api_routes() {
        let dir = tempfile::tempdir().unwrap();
        let web = dir.path().join("web");
        std::fs::create_dir(&web).unwrap();
        std::fs::write(web.join("index.html"), "<h1>Habit-at</h1>").unwrap();
        std::fs::write(web.join("app.js"), "export {};").unwrap();
        let app = app(
            Arc::new(HabitStore::new(dir.path().join("habits.json"))),
            &web,
        );

        for (path, status, content) in [
            ("/", StatusCode::OK, "<h1>Habit-at</h1>"),
            ("/app.js", StatusCode::OK, "export {};"),
            ("/missing.js", StatusCode::NOT_FOUND, ""),
            ("/api/exercise", StatusCode::OK, "[]"),
        ] {
            let response = app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), status);
            let body = to_bytes(response.into_body(), 1024).await.unwrap();
            assert_eq!(&body[..], content.as_bytes());
        }
    }
}
