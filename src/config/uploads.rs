use laravel::config::Section;

/// Ceilings on stored attachments, so no account can fill the disk.
#[derive(Debug, Clone, Section)]
pub struct UploadSettings {
    #[env("MAX_FILES_PER_TASK", default = 20)]
    pub max_files_per_task: u64,
    #[env("MAX_UPLOAD_BYTES_PER_USER", default = 104857600)]
    pub max_bytes_per_user: i64,
}
