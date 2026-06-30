use spotifiers::Spotifiers;

#[tokio::main]
pub async fn main() {
    let mut spotifiers = Spotifiers::default();
    spotifiers.login.load_or_login().await.unwrap();
}
