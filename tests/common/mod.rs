use serde_json::json;

use soaricarus_auth::callers;

pub fn get_test_register_request() -> callers::register::request::Request {
    callers::register::request::Request {
        username: String::from("somethingsss"),
        password: String::from("Raindown!"),
        email: String::from("dev@null.com"),
        phone: String::from("1234567890"),
        firstname: String::from("Bob"),
        lastname: String::from("Smith"),
    }
}

pub fn get_test_register_payload(usr: &callers::register::request::Request) -> serde_json::Value {
    json!({
        "username": &usr.username,
        "password": &usr.password,
        "email": &usr.email,
        "phone": &usr.phone,
        "firstname": &usr.firstname,
        "lastname": &usr.lastname,
    })
}

pub fn get_test_login_payload(usr: &callers::login::request::Request) -> serde_json::Value {
    json!({
        "username": &usr.username,
        "password": &usr.password,
    })
}

pub mod db_mgr {
    use std::str::FromStr;

    pub const LIMIT: usize = 6;

    pub async fn get_pool() -> Result<sqlx::PgPool, sqlx::Error> {
        let tm_db_url = sienvy::environment::get_db_url().value;
        let tm_options = sqlx::postgres::PgConnectOptions::from_str(&tm_db_url).unwrap();
        sqlx::PgPool::connect_with(tm_options).await
    }

    pub async fn generate_db_name() -> String {
        let db_name =
            get_database_name().await.unwrap() + &"_" + &uuid::Uuid::new_v4().to_string()[..LIMIT];
        db_name
    }

    pub async fn connect_to_db(db_name: &str) -> Result<sqlx::PgPool, sqlx::Error> {
        let db_url = sienvy::environment::get_db_url().value;
        let options = sqlx::postgres::PgConnectOptions::from_str(&db_url)?.database(db_name);
        sqlx::PgPool::connect_with(options).await
    }

    pub async fn create_database(
        template_pool: &sqlx::PgPool,
        db_name: &str,
    ) -> Result<(), sqlx::Error> {
        let create_query = format!("CREATE DATABASE {}", db_name);
        match sqlx::query(sqlx::AssertSqlSafe(create_query))
            .execute(template_pool)
            .await
        {
            Ok(_) => Ok(()),
            Err(e) => Err(e),
        }
    }

    // Function to drop a database
    pub async fn drop_database(
        template_pool: &sqlx::PgPool,
        db_name: &str,
    ) -> Result<(), sqlx::Error> {
        let drop_query = format!("DROP DATABASE IF EXISTS {} WITH (FORCE)", db_name);
        sqlx::query(sqlx::AssertSqlSafe(drop_query))
            .execute(template_pool)
            .await?;
        Ok(())
    }

    pub async fn get_database_name() -> Result<String, Box<dyn std::error::Error>> {
        let database_url = sienvy::environment::get_db_url().value;

        let parsed_url = url::Url::parse(&database_url)?;
        if parsed_url.scheme() == "postgres" || parsed_url.scheme() == "postgresql" {
            match parsed_url
                .path_segments()
                .and_then(|segments| segments.last().map(|s| s.to_string()))
            {
                Some(sss) => Ok(sss),
                None => Err("Error parsing".into()),
            }
        } else {
            // Handle other database types if needed
            Err("Error parsing".into())
        }
    }
}

pub mod test_data {
    use super::json;

    pub const UPDATED_FIRSTNAME: &str = "Bolt";
    pub const UPDATED_LASTNAME: &str = "Thunder";

    pub fn get_updated_password(user_id: &uuid::Uuid) -> serde_json::Value {
        json!({
            "username": "somethingsss",
            "user_id": user_id,
            "current_password": "Raindown!",
            "updated_password": "SpeakWithUrChest22!",
            "confirmed_password": "SpeakWithUrChest22!"
        })
    }

    pub fn update_user_profile(
        user_id: &uuid::Uuid,
        firstname: &str,
        lastname: &str,
    ) -> serde_json::Value {
        json!({
            "firstname": firstname,
            "lastname": lastname,
            "user_id": user_id
        })
    }
}

pub mod requests {
    use super::*;
    use soaricarus_auth;
    use soaricarus_auth::callers;
    use tower::ServiceExt; // for `call`, `oneshot`, and `ready`

    pub async fn register(
        app: &axum::Router,
        usr: &callers::register::request::Request,
    ) -> Result<axum::response::Response, std::convert::Infallible> {
        let payload = get_test_register_payload(&usr);
        let req = axum::http::Request::builder()
            .method(axum::http::Method::POST)
            .uri(callers::endpoints::REGISTER)
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(payload.to_string()))
            .unwrap();

        app.clone().oneshot(req).await
    }

    pub async fn login(
        app: &axum::Router,
        usr: &super::callers::login::request::Request,
    ) -> Result<axum::response::Response, std::convert::Infallible> {
        let payload = super::get_test_login_payload(&usr);
        let req = axum::http::Request::builder()
            .method(axum::http::Method::POST)
            .uri(callers::endpoints::LOGIN)
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(payload.to_string()))
            .unwrap();

        app.clone().oneshot(req).await
    }

    pub async fn update_password(
        app: &axum::Router,
        user_id: &uuid::Uuid,
    ) -> Result<axum::response::Response, std::convert::Infallible> {
        let payload = super::test_data::get_updated_password(user_id);
        let req = axum::http::Request::builder()
            .method(axum::http::Method::PATCH)
            .uri(callers::endpoints::UPDATE_PASSWORD)
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(payload.to_string()))
            .unwrap();

        app.clone().oneshot(req).await
    }

    pub async fn get_user_profile(
        app: &axum::Router,
        user_id: &uuid::Uuid,
    ) -> Result<axum::response::Response, std::convert::Infallible> {
        let raw_uri = String::from(callers::endpoints::GET_USER_PROFILE);
        let end_index = raw_uri.len() - 4;

        let uri = format!("{}{user_id}", (&raw_uri[..end_index]).to_string());
        let req = axum::http::Request::builder()
            .method(axum::http::Method::GET)
            .uri(uri)
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::empty())
            .unwrap();
        app.clone().oneshot(req).await
    }

    pub async fn update_user_profile(
        app: &axum::Router,
        user_id: &uuid::Uuid,
        firstname: &str,
        lastname: &str,
    ) -> Result<axum::response::Response, std::convert::Infallible> {
        let payload = super::test_data::update_user_profile(user_id, firstname, lastname);
        let req = axum::http::Request::builder()
            .method(axum::http::Method::PUT)
            .uri(callers::endpoints::UPDATE_USER_PROFILE)
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(payload.to_string()))
            .unwrap();

        app.clone().oneshot(req).await
    }
}
