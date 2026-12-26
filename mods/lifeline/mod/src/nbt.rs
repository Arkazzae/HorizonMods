use mod_api::{AttachmentError, Compound, Tag};
pub fn long(data: &Compound, key: &str) -> Result<i64, AttachmentError> {
    match data.get(&key.into()) {
        Some(Tag::Long(value)) => Ok(*value),
        _ => Err(AttachmentError::Decode),
    }
}
pub fn text(data: &Compound, key: &str) -> Result<String, AttachmentError> {
    match data.get(&key.into()) {
        Some(Tag::String(value)) => value.to_string().map_err(|_| AttachmentError::Decode),
        _ => Err(AttachmentError::Decode),
    }
}
