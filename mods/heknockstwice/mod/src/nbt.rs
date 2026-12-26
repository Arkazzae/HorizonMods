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

pub fn floats<const N: usize>(values: [(&str, f32); N]) -> Compound {
    values
        .map(|(key, value)| (key.into(), Tag::Float(value.to_bits())))
        .into()
}

pub fn text(data: &Compound, key: &str) -> Result<String, AttachmentError> {
    match data.get(&key.into()) {
        Some(Tag::String(value)) => value.to_string().map_err(|_| AttachmentError::Decode),
        _ => Err(AttachmentError::Decode),
    }
}
