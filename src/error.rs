use thiserror::Error;

#[derive(Debug, Error)]
pub enum SpotifiersError {
    #[error("Playwright Error : {0}")]
    Playwright(#[from] playwright_rs::Error),
    #[error("Confy Error : {0}")]
    Confy(#[from] confy::ConfyError),
    #[error("IO Error : {0}")]
    Io(#[from] std::io::Error),
    #[error("Url Error : {0}")]
    Url(String),
}
