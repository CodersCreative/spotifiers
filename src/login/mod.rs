use crate::{SPOTIFIERS_CONFIG, error::SpotifiersError};
use playwright_rs::{Cookie, Playwright, protocol::BrowserContextOptionsBuilder};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    time::{Duration, Instant},
};

const SPOTIFY_LOGIN_URL: &str = "https://accounts.spotify.com/login";
const SPOTIFY_HOME_URL: &str = "https://open.spotify.com/";

#[derive(Default, Clone, Serialize, Deserialize)]
pub enum LoginState {
    #[default]
    NotLoggedIn,
    LoggedIn {
        sp_dc: String,
        expiry: Option<f64>,
    },
}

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

    #[inline]
    pub async fn load_or_login(&mut self) -> Result<(), SpotifiersError> {
        match confy::load(SPOTIFIERS_CONFIG, Some("login")) {
            Err(_) | Ok(LoginState::NotLoggedIn) => self.login().await,
            Ok(x) => {
                *self = x;
                Ok(())
            }
        }
    }

    pub async fn login(&mut self) -> Result<(), SpotifiersError> {
        let playwright = Playwright::launch().await?;
        let mut path = confy::get_configuration_file_path(SPOTIFIERS_CONFIG, None)?;
        if path.is_file() {
            let _ = path.pop();
        }
        fs::create_dir_all(path.clone())?;

        let browser = playwright
            .chromium()
            .launch_persistent_context_with_options(
                path.display().to_string(),
                BrowserContextOptionsBuilder::default()
                    .headless(false)
                    .build(),
            )
            .await?;

        if let x @ Self::LoggedIn { .. } =
            Self::get_sp_dc(browser.cookies(Some(&[SPOTIFY_HOME_URL])).await?)
        {
            confy::store(SPOTIFIERS_CONFIG, Some("login"), x.clone())?;
            *self = x;
            return Ok(());
        }

        let page = browser.new_page().await?;
        let _ = page.goto(SPOTIFY_LOGIN_URL, None).await?;
        let started = Instant::now();

        while started.elapsed().as_secs() < 300 {
            match Self::get_sp_dc(browser.cookies(Some(&[SPOTIFY_HOME_URL])).await?) {
                Self::NotLoggedIn => {}
                x => {
                    confy::store(SPOTIFIERS_CONFIG, Some("login"), x.clone())?;
                    *self = x;
                    return Ok(());
                }
            }

            std::thread::sleep(Duration::from_secs(1));
        }

        Ok(())
    }
}
