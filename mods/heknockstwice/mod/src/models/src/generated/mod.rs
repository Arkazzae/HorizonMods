use crate::Model;
mod krampus;
mod krampus_postman;
mod krampus_sack;
pub static MODELS: [&Model; 3] = [&krampus::KRAMPUS, &krampus_postman::KRAMPUS_POSTMAN, &krampus_sack::KRAMPUS_SACK];
