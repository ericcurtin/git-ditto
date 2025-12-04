use anyhow::{Context, Result};
use clap::{Parser, ValueEnum};
use serde::{Deserialize, Serialize};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, ValueEnum)]
enum Endpoint {
    Dmr,
    Llamacpp,
    Ollama,
    Openrouter,
    Openai,
    Vllm,
}

#[derive(Parser, Debug)]
#[command(name = "git-ditto")]
#[command(about = "Git commit with AI-generated commit messages", long_about = None)]
struct Args {
    /// AI endpoint to use
    #[arg(
        short,
        long,
        value_enum,
        default_value = "ollama",
        env = "GIT_DITTO_ENDPOINT"
    )]
    endpoint: Endpoint,

    /// API endpoint URL
    #[arg(long, env = "GIT_DITTO_URL")]
    url: Option<String>,

    /// API key (for endpoints that require it)
    #[arg(long, env = "GIT_DITTO_API_KEY")]
    api_key: Option<String>,

    /// Model name to use
    #[arg(short, long, env = "GIT_DITTO_MODEL")]
    model: Option<String>,
}

#[derive(Serialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<Message>,
    temperature: f32,
    max_tokens: u32,
}

#[derive(Serialize, Deserialize, Clone)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct OpenAIResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Serialize)]
struct OllamaRequest {
    model: String,
    prompt: String,
    stream: bool,
}

#[derive(Deserialize)]
struct OllamaResponse {
    response: String,
}

fn get_staged_diff() -> Result<String> {
    let output = Command::new("git")
        .args(["diff", "--cached"])
        .output()
        .context("Failed to execute git diff")?;

    if !output.status.success() {
        anyhow::bail!("Git diff command failed");
    }

    let diff = String::from_utf8(output.stdout).context("Failed to parse git diff output")?;

    if diff.trim().is_empty() {
        anyhow::bail!("No staged changes found. Use 'git add' to stage changes first.");
    }

    Ok(diff)
}

fn generate_commit_message(args: &Args, diff: &str) -> Result<String> {
    let prompt = format!(
        "Generate a concise git commit message for the following changes. \
        Follow conventional commit format (e.g., 'feat:', 'fix:', 'docs:', etc.). \
        Keep it under 72 characters for the first line. Only respond with the commit message, \
        no explanations.\n\nChanges:\n{}",
        diff
    );

    match args.endpoint {
        Endpoint::Ollama => generate_ollama(args, &prompt),
        Endpoint::Openai => generate_openai(args, &prompt),
        Endpoint::Openrouter => generate_openai(args, &prompt), // Uses OpenAI-compatible API
        Endpoint::Llamacpp => generate_openai(args, &prompt),   // Uses OpenAI-compatible API
        Endpoint::Vllm => generate_openai(args, &prompt),       // Uses OpenAI-compatible API
        Endpoint::Dmr => generate_openai(args, &prompt),        // Uses OpenAI-compatible API
    }
}

fn generate_ollama(args: &Args, prompt: &str) -> Result<String> {
    let url = args
        .url
        .as_deref()
        .unwrap_or("http://localhost:11434/api/generate");
    let model = args.model.as_deref().unwrap_or("llama3.2");

    let request = OllamaRequest {
        model: model.to_string(),
        prompt: prompt.to_string(),
        stream: false,
    };

    let client = reqwest::blocking::Client::new();
    let response = client
        .post(url)
        .json(&request)
        .send()
        .context("Failed to send request to Ollama")?;

    if !response.status().is_success() {
        anyhow::bail!("Ollama API request failed: {}", response.status());
    }

    let ollama_response: OllamaResponse =
        response.json().context("Failed to parse Ollama response")?;

    Ok(ollama_response.response.trim().to_string())
}

fn generate_openai(args: &Args, prompt: &str) -> Result<String> {
    let url = match args.endpoint {
        Endpoint::Openai => args
            .url
            .as_deref()
            .unwrap_or("https://api.openai.com/v1/chat/completions"),
        Endpoint::Openrouter => args
            .url
            .as_deref()
            .unwrap_or("https://openrouter.ai/api/v1/chat/completions"),
        Endpoint::Llamacpp => args
            .url
            .as_deref()
            .unwrap_or("http://localhost:8080/v1/chat/completions"),
        Endpoint::Vllm => args
            .url
            .as_deref()
            .unwrap_or("http://localhost:8000/v1/chat/completions"),
        Endpoint::Dmr => args
            .url
            .as_deref()
            .unwrap_or("http://localhost:5000/v1/chat/completions"),
        Endpoint::Ollama => unreachable!("Ollama uses generate_ollama function"),
    };

    let model = args.model.as_deref().unwrap_or("gpt-4o-mini");

    let request = OpenAIRequest {
        model: model.to_string(),
        messages: vec![Message {
            role: "user".to_string(),
            content: prompt.to_string(),
        }],
        temperature: 0.7,
        max_tokens: 200,
    };

    let client = reqwest::blocking::Client::new();
    let mut req_builder = client.post(url).json(&request);

    if let Some(api_key) = &args.api_key {
        req_builder = req_builder.bearer_auth(api_key);
    }

    let response = req_builder
        .send()
        .context("Failed to send request to API")?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response
            .text()
            .unwrap_or_else(|_| "Unable to read response body".to_string());
        anyhow::bail!("API request failed: {} - {}", status, body);
    }

    let openai_response: OpenAIResponse =
        response.json().context("Failed to parse API response")?;

    openai_response
        .choices
        .first()
        .map(|choice| choice.message.content.trim().to_string())
        .context("No response from API")
}

fn edit_message(message: &str) -> Result<String> {
    let edited = edit::edit(message).context("Failed to open editor")?;
    let edited = edited.trim();

    if edited.is_empty() {
        anyhow::bail!("Commit message is empty. Aborting commit.");
    }

    Ok(edited.to_string())
}

fn commit_changes(message: &str) -> Result<()> {
    let status = Command::new("git")
        .args(["commit", "-m", message])
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .context("Failed to execute git commit")?;

    if !status.success() {
        anyhow::bail!("Git commit failed");
    }

    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();

    println!("Getting staged changes...");
    let diff = get_staged_diff()?;

    println!("Generating commit message using {:?}...", args.endpoint);
    let message = generate_commit_message(&args, &diff)?;

    println!("\nGenerated commit message:\n{}\n", message);
    println!("Opening editor...");

    let final_message = edit_message(&message)?;

    println!("\nCommitting changes...");
    commit_changes(&final_message)?;

    println!("✓ Commit successful!");

    Ok(())
}
