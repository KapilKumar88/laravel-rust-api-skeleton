use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ErrorLog {
    pub id: u64,
    pub error_id: String,
    pub class: String,
    pub function: String,
    pub message: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
