use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "media")]
pub struct Media {
    pub id: u64,
    pub task_id: u64,
    pub file_name: String,
    pub original_file_name: String,
    pub mime_type: String,
    pub extension: String,
    pub size: i64,
    pub path: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
