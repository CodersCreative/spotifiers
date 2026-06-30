use thiserror::Error;

#[derive(Debug, Error)]
pub enum SpotifiersError {
    #[error("A Playwright error occurred : {0}")]
    Playwright(#[from] playwright_rs::Error),
}
