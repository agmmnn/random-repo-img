use serde::Deserialize;
use reqwest::header;
use anyhow::Result;
use std::env;

#[derive(Deserialize, Debug)]
pub struct GithubFile {
    pub name: String,
    pub download_url: Option<String>,
    #[serde(rename = "type")]
    pub file_type: String,
}

#[derive(Clone)]
pub struct GithubClient {
    client: reqwest::Client,
}

impl GithubClient {
    pub fn new() -> Result<Self> {
        let api_key = env::var("GH_API_KEY").unwrap_or_else(|_| "".to_string());

        let mut headers = header::HeaderMap::new();
        headers.insert(header::USER_AGENT, header::HeaderValue::from_static("random-repo-img"));
        if !api_key.is_empty() {
             headers.insert(header::AUTHORIZATION, header::HeaderValue::from_str(&format!("token {}", api_key))?);
        }

        let client = reqwest::Client::builder()
            .default_headers(headers)
            .build()?;

        Ok(Self { client })
    }

    pub async fn get_repo_images(&self, owner: &str, repo: &str, path: &str) -> Result<Vec<String>> {
        let url = format!("https://api.github.com/repos/{}/{}/contents/{}", owner, repo, path);
        let resp = self.client.get(&url).send().await?;

        if !resp.status().is_success() {
             return Err(anyhow::anyhow!("GitHub API error: {}", resp.status()));
        }

        let files: Vec<GithubFile> = resp.json().await?;

        let img_urls: Vec<String> = files.into_iter()
            .filter_map(|f| {
                if let Some(url) = f.download_url {
                    let lower_url = url.to_lowercase();
                    if lower_url.ends_with(".jpg") || lower_url.ends_with(".png") || lower_url.ends_with(".jpeg") {
                        return Some(url);
                    }
                }
                None
            })
            .collect();

        Ok(img_urls)
    }

    pub async fn download_image(&self, url: &str) -> Result<bytes::Bytes> {
        let resp = self.client.get(url).send().await?;
        if !resp.status().is_success() {
             return Err(anyhow::anyhow!("Failed to download image: {}", resp.status()));
        }
        Ok(resp.bytes().await?)
    }
}
