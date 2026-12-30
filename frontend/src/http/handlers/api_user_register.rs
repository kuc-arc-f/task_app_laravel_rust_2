//use anyhow::{ensure, Context, Result};
use laravel::prelude::*;

use argon2::{Argon2, PasswordHasher};
use argon2::password_hash::{SaltString, rand_core::OsRng};
use dotenvy::dotenv;
use reqwest;
use serde_json::json;
use serde::{Deserialize, Serialize};
use std::env;

#[laravel::input]
pub struct NewPost {
    name: String,
    email: String,
    password: String,
}
#[derive(Debug, Serialize, Deserialize)]
struct SendPost {
    name: String,
    email: String,
    password: String,
}
/// パスワードをハッシュ化して PHC 文字列を返す
pub fn hash_password(password: &str) -> anyhow::Result<String, String> {
    let argon2 = Argon2::default();

    // ランダムソルト生成
    let salt = SaltString::generate(&mut OsRng);

    // ハッシュを生成して PHC 形式の文字列にする（例: $argon2id$v=19$m=4096,t=3,p=1$...）
    let password_hash = argon2.hash_password(password.as_bytes(), &salt)
    .expect("error , hash_password");

    Ok(password_hash.to_string())
}
fn normalize_email(e: &str) -> String {
    e.trim().to_lowercase()
}
fn valid_email(e: &str) -> bool {
    e.len() <= 254 && e.contains('@') && !e.starts_with('@') && !e.ends_with('@') && !e.contains(' ')
}

pub async fn register(request: Request) -> laravel::Result<std::string::String> {
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");

    let req: NewPost = request.parse()?;
    println!("name: {:?}", req.name);
    println!("email: {:?}, password: {:?}", req.email, req.password);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    let name = req.name;
    let email = normalize_email(&req.email);
    let password = req.password.clone();
    if !valid_email(&email) {
        println!("メールアドレスが不正です");
        json_response = json!({ "ret": -1 , "data": "メールアドレスが不正です".to_string() });
        return Ok(json_response.to_string());
    }
    if req.password.len() < 8 || req.password.len() > 128 {
        println!("パスワードは 8〜128 文字にしてください");
        json_response = json!({ "ret": -1 , "message": "パスワードは 8〜128 文字にしてください".to_string() ,"data": "".to_string() });
        return Ok(json_response.to_string());
    }
    let client = reqwest::Client::new();
    #[derive(Debug, Serialize, Deserialize)]
    struct UserSend {
        email: String,
        password: String,
    }     
    let mut api_path = format!("{api_url}/api/user_get");
    println!("api_path={}", api_path);
    let send_body = SendPost {
        name: name.clone(),
        email: email.clone(),
        password: password.clone()
    };
    let api_path = format!("{api_url}/api/signup");
    println!("api_path={}", api_path);

    let res = client
        .post(&api_path)
        .json(&send_body)
        .send()
        .await?;

    let status = res.status();
    let text = res.text().await?;
    println!("Status: {}\nBody: {}", status, text);

    json_response = json!({ "ret": 1 , "message": "".to_string() , "data": String::new() });
    return Ok(json_response.to_string());
}
