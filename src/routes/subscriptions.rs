use actix_web::{HttpResponse, web};
// use chrono::Utc;
use sqlx::PgPool;
// use uuid::Uuid;

#[derive(serde::Deserialize)]
pub struct FormData {
    email: String,
    name: String,
}

pub async fn subscribe(form: web::Form<FormData>, _db_pool: web::Data<PgPool>) -> HttpResponse {
    //     let result = sqlx::query!(
    //         r#"
    // INSERT INTO subscriptions (id, email, name, subscribed_at)
    // VALUES ($1, $2, $3, $4)
    // "#,
    //         Uuid::new_v4(),
    //         form.email,
    //         form.name,
    //         Utc::now()
    //     )
    //     // We use `get_ref` to get an immutable reference to the `PgConnection`
    //     // wrapped by `web::Data`.
    //     .execute(db_pool.get_ref())
    //     .await;

    //     match result {
    //         Ok(_) => HttpResponse::Ok().finish(),
    //         Err(e) => {
    //             eprintln!("Failed to execute query: {e}");
    //             HttpResponse::InternalServerError().finish()
    //         }
    //     }

    println!("form email is {}", form.email);
    println!("form name is {}", form.name);

    HttpResponse::Ok().finish()
}
