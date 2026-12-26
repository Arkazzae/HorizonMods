//! Reading saved numbers. `Tag` keeps floats as bits, so that equal values stay equal.

use mod_api::{AttachmentError, Compound, Tag};

pub fn float(data: &Compound, key: &str) -> Result<f32, AttachmentError> {
    match data.get(&key.into()) {
        Some(Tag::Float(bits)) => Ok(f32::from_bits(*bits)),
        _ => Err(AttachmentError::Decode),
    }
}

pub fn long(data: &Compound, key: &str) -> Result<i64, AttachmentError> {
    match data.get(&key.into()) {
        Some(Tag::Long(value)) => Ok(*value),
        _ => Err(AttachmentError::Decode),
    }
}
