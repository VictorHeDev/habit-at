use std::{collections::BTreeSet, sync::Arc};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, put},
};
use chrono::NaiveDate;
use habit_at::HabitStore;
use serde::Deserialize;

fn app(store: Arc<HabitStore>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/exercise", get(exercise_days))
        .route("/api/exercise/{date}", put(set_exercised))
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
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3141").await?;
    axum::serve(listener, app(Arc::new(HabitStore::new(path)))).await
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
        let response = app(Arc::new(HabitStore::new(dir.path().join("habits.json"))))
            .oneshot(Request::get("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn exercise_can_be_recorded_and_removed() {
        let dir = tempfile::tempdir().unwrap();
        let app = app(Arc::new(HabitStore::new(dir.path().join("habits.json"))));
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
        let app = app(Arc::new(HabitStore::new(dir.path().join("habits.json"))));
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
        let app = app(Arc::new(HabitStore::new(
            dir.path().join("missing").join("habits.json"),
        )));
        let request = Request::put("/api/exercise/2027-01-01")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"exercised":true}"#))
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }
}
