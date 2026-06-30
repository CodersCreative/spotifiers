use crate::login::LoginState;

pub mod error;
pub mod login;

pub const SPOTIFIERS_CONFIG: &str = "spotifiers";

#[derive(Default)]
pub struct Spotifiers {
    pub login: LoginState,
}
