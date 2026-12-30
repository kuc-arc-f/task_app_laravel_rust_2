//use anyhow::{ensure, Context, Result};
use laravel::prelude::*;

use dotenvy::dotenv;
use reqwest;
use serde_json::json;
use serde::{Deserialize, Serialize};
use std::env;

#[laravel::input]
pub struct NewPost {
    chat_id: i64,
    user_id: i64,
    chat_post_id: i64,
    body: String,
}
#[laravel::input]
pub struct ListPost {
    chat_post_id: i64,
}
#[laravel::input]
pub struct DeletePost {
    id: i64,
}
#[derive(Debug, Serialize, Deserialize)]
struct SendPost {
    action_name: String, 
    table: String,
    sql: String,
}

pub async fn add(request: Request) -> laravel::Result<std::string::String> {
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");

    let req: NewPost = request.parse()?;
    println!("body: {:?}", req.body);
    println!("chat_post_id: {:?}", req.chat_post_id);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });

    let client = reqwest::Client::new();
    let sql= format!(r#"INSERT INTO Thread 
     (chatId, userId , chatPostId, body ) 
     VALUES 
     ({}, {}, {} , '{}')"#
      , req.chat_id
      , req.user_id
      , req.chat_post_id
      , req.body);
    println!("sql={}", sql);    
    let send_body = SendPost {
        action_name: "update".to_string(),
        table: "thread".to_string(),
        sql: sql.to_string(),
    };
    let api_path = format!("{api_url}/api/update"); 
    println!("api_path={}", api_path); 
    let res = client
        .post(&api_path)
        .json(&send_body)
        .send()
        .await?;

    let status = res.status();
    let text = res.text().await?;
    println!("Status: {}\nBody: {}", status, text);    

    return Ok(json_response.to_string());
}

pub async fn delete(request: Request) -> laravel::Result<std::string::String> {
   println!("#delete-start");
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");

    let req: DeletePost = request.parse()?;
    println!("id={:?}", req.id);
    let mut json_response = json!({ "ret": -1 , "message": "".to_string() , "data": "".to_string() });
    //return Ok(json_response.to_string());

    let client = reqwest::Client::new();
    let sql= format!(r#"DELETE FROM Thread  
    WHERE id={};"# , req.id);
    println!("sql={}", sql);    
    let send_body = SendPost {
        action_name: "update".to_string(),
        table: "thread".to_string(),
        sql: sql.to_string(),
    };
    let api_path = format!("{api_url}/api/update");    
    println!("api_path={}", api_path);
    let res = client
        .post(&api_path)
        .json(&send_body)
        .send()
        .await?;

    let status = res.status();
    let text = res.text().await?;
    println!("Status: {}\nBody: {}", status, text); 

    return Ok(json_response.to_string());
}

pub async fn list(request: Request) -> laravel::Result<std::string::String> {
   dotenv().ok();
   let api_url = env::var("API_URL")
        .expect("API_URL が設定されていません");

    let req: ListPost = request.parse()?;
    println!("chat_post_id: {:?}", req.chat_post_id);    
    let sql= format!(r#"SELECT 
 Thread.id as thread_id
,Thread.chatId
,Thread.chatPostId
,Thread.userId
,Thread.title
,Thread.body
,Thread.createdAt
,Thread.updatedAt
,User.name
FROM Thread
INNER JOIN ChatPost ON
(Thread.chatPostId = ChatPost.id)        
LEFT OUTER JOIN User ON
(User.id = Thread.userId)
WHERE Thread.chatPostId = {}
ORDER BY Thread.id DESC
LIMIT 1000;
"# , req.chat_post_id);

    #[derive(Debug, Serialize, Deserialize, Clone)]
    struct ListSend {
        action_name: String,
        sql: String,
    }    
    let send_body = ListSend {
        action_name: "ex_chat_thread_list".to_string(),
        sql: sql.to_string(),
    };
    let api_path = format!("{api_url}/api/extra");
    println!("api_path={}", api_path);
    let client = reqwest::Client::new();    
    let res = client
        .post(&api_path)
        .json(&send_body)
        .send()
        .await?;

    let status = res.status();
    let text = res.text().await?;
    println!("Status: {}\nBody: {}", status, text); 

    let mut json_response = json!({ "ret": 1, "message": "".to_string() , "data": text.to_string() });

    return Ok(json_response.to_string());
}
