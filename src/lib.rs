use crate::login::LoginState;

pub mod error;
pub mod login;

#[derive(Default)]
pub struct Spotifiers {
    pub login: LoginState,
}
