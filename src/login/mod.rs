use playwright_rs::{Cookie, Playwright};

use crate::error::SpotifiersError;

#[derive(Default)]
pub enum LoginState {
    #[default]
    NotLoggedIn,
    LoggedIn {
        sp_dc: String,
        expiry: Option<f64>,
    },
}

const SPOTIFY_LOGIN_URL: &str = "https://accounts.spotify.com/login";
const SPOTIFY_HOME_URL: &str = "https://open.spotify.com/";

impl LoginState {
    #[inline]
    pub fn get_sp_dc(cookies: Vec<Cookie>) -> Self {
        cookies
            .into_iter()
            .find(|x| x.name == "sp_dc")
            .map(|x| Self::LoggedIn {
                sp_dc: x.value,
                expiry: if x.expires == -1.0 {
                    None
                } else {
                    Some(x.expires)
                },
            })
            .unwrap_or(Self::NotLoggedIn)
    }

    pub async fn login(&mut self) -> Result<(), SpotifiersError> {
        let playwright = Playwright::launch().await?;
        let browser = playwright.chromium().launch_persistent_context("").await?;
        let page = if let Some(first) = browser.pages().first() {
            first.clone()
        } else {
            browser.new_page().await?
        };

        let _ = page.goto(SPOTIFY_LOGIN_URL, None).await?;

        match Self::get_sp_dc(browser.cookies(Some(&[SPOTIFY_HOME_URL])).await?) {
            Self::NotLoggedIn => {}
            x => *self = x,
        }

        Ok(())
    }
}
