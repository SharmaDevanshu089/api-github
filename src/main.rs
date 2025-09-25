use reqwest::Client;
use serde::Deserialize;
use tokio::main;

const URL: &str = "https://api.github.com/repos/SharmaDevanshu089/AutoCrate/releases/latest";

#[derive(Deserialize, Debug)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub published_at: String,
    pub name: Option<String>,
}
#[tokio::main]
async fn main() {
    println!("{}", request().await);
}
async fn request() -> String {
    let Client = Client::new();
    let github_said = Client
        .get(URL)
        .header("User-Agent", "Devanshu")
        .send()
        .await
        .expect("Error Happens");
    let release = github_said
        .json::<ReleaseInfo>()
        .await
        .expect("Error Occurs");
    return release.tag_name;
}
