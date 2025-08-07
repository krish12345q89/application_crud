use chrono::{ DateTime, Utc };
use fake::{
    faker::{ chrono::en::DateTimeBetween, lorem::en::Sentence, name::en::Name },
    Dummy,
    Fake,
    Faker,
};
use serde::{ Deserialize, Serialize };
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Dummy, ToSchema,Clone)]
pub struct Application {
    #[dummy(expr = "Uuid::new_v4().to_string()")]
    #[schema(example = "123e4567-e89b-12d3-a456-426614174000")]
    pub id: String,

    #[dummy(expr = "Name().fake()")]
    pub permit_number: String,

    #[dummy(expr = "Faker.fake::<i64>() % 10000")] // fake last 4 digits
    pub card_ending: i64,

    #[dummy(expr = "Faker.fake::<f64>()")]
    pub total_paid: f64,

    #[dummy(expr = "DateTimeBetween(Utc::now() - chrono::Duration::days(30), Utc::now()).fake()")]
    pub date: DateTime<Utc>,

    #[dummy(expr = "Faker.fake::<i64>()")]
    pub receipt_no: i64,

    #[dummy(expr = "Some(Sentence(1..3).fake())")]
    pub address: Option<String>,

    #[dummy(expr = "Faker.fake()")]
    pub version: String,

    #[dummy(expr = "Utc::now().to_rfc3339()")]
    pub created_at: String,

    #[dummy(expr = "Utc::now().to_rfc3339()")]
    pub updated_at: String,
}
