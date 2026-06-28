use async_openai::{Client, config::OpenAIConfig};
use clap::{Arg, Command};
use serde_json::{Value, json};
use std::{env, process};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let matches = Command::new("claude_code")
        .about("claude code in rust")
        .arg(Arg::new("prompt").short('p').long("prompt").required(true))
        .get_matches();

    let prompt = matches.get_one::<String>("prompt").unwrap();

    let base_url = env::var("OPENROUTER_BASE_URL")
        .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());

    let api_key = env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
        eprintln!("OPENROUTER_API_KEY is not set");
        process::exit(1);
    });

    let config = OpenAIConfig::new()
        .with_api_base(base_url)
        .with_api_key(api_key);

    let client = Client::with_config(config);
    let mut messages: Vec<Value> = vec![json!(
     {   "role" : "user",
        "content" : prompt}
    )];

    loop {
        #[allow(unused_variables)]
        let response: Value = client
            .chat()
            .create_byot(json!({
                "messages": messages,
                "model": "anthropic/claude-haiku-4.5",
                "tools": [
                    {
                        "type": "function",
                        "function": {
                            "name": "Read",
                            "description": "Read and return the contents of a file",
                            "parameters": {
                                "type": "object",
                                "properties": {
                                    "file_path": {
                                        "type": "string",
                                        "description": "The path to the file to read"
                                    }
                                },
                                "required": ["file_path"]
                            }
                        }
                    },
                    {
                        "type": "function",
                        "function": {
                          "name": "Write",
                          "description": "Write content to a file",
                          "parameters": {
                            "type": "object",
                            "required": ["file_path", "content"],
                            "properties": {
                              "file_path": {
                                "type": "string",
                                "description": "The path of the file to write to"
                              },
                              "content": {
                                "type": "string",
                                "description": "The content to write to the file"
                              }
                            }
                          }
                        }
                      },
                      {
                        "type": "function",
                        "function": {
                          "name": "Bash",
                          "description": "Execute a shell command",
                          "parameters": {
                            "type": "object",
                            "required": ["command"],
                            "properties": {
                              "command": {
                                "type": "string",
                                "description": "The command to execute"
                              }
                            }
                          }
                        }
                      }


                ]
            }))
            .await?;

        let message = &response["choices"][0]["message"];

        messages.push(serde_json::to_value(&message)?);

        // You can use print statements as follows for debugging, they'll be visible when running tests.
        eprintln!("Logs from your program will appear here!");

        let message = &response["choices"][0]["message"];
        let tool_calls = &message["tool_calls"];

        if tool_calls.is_array() && !tool_calls.as_array().unwrap().is_empty() {
            let first_call = &tool_calls[0];
            let fn_name = first_call["function"]["name"].as_str().unwrap_or("");
            let fn_args: Value =
                serde_json::from_str(first_call["function"]["arguments"].as_str().unwrap_or("{}"))?;

            if fn_name == "Read" {
                let file_path = fn_args["file_path"].as_str().unwrap_or("");
                let contents = std::fs::read_to_string(file_path)?;
                let call_id: &str = first_call["id"].as_str().unwrap_or("");

                messages.push(json!({
                    "role" : "tool",
                    "tool_call_id" : call_id,
                    "content" : contents
                }));
            } else if fn_name == "Write" {
                let file_path = fn_args
                    .get("file_path")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let content = fn_args
                    .get("content")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                std::fs::write(file_path, content)?;
                let call_id: &str = first_call["id"].as_str().unwrap_or("");

                messages.push(json!({
                        "role" : "tool",
                        "tool_call_id" : call_id,
                        "content" : "OK"
                    }
                ));
            } else if fn_name == "Bash" {
                let command = fn_args["command"].as_str().unwrap_or("");

                let output = std::process::Command::new("sh")
                    .arg("-c")
                    .arg(command)
                    .output()?;
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);
                let call_id: &str = first_call["id"].as_str().unwrap_or("");

                let result = format!("{}{}", stdout, stderr);
                messages.push(json!({
                    "role": "tool",
                    "tool_call_id": call_id,
                    "content": result
                }));
            }
        } else if let Some(content) = message["content"].as_str() {
            println!("{}", content);
            break;
        }
    }

    Ok(())
}
