# git-ditto

Git commit with AI-generated commit messages.

`git-ditto` works like `git commit` but uses AI to automatically generate a commit message based on your staged changes. It opens a text editor so you can review and edit the message before committing.

## Features

- 🤖 AI-powered commit message generation
- ✏️ Interactive editor for message refinement
- 🔌 Multiple AI endpoint support:
  - OpenAI
  - OpenRouter
  - Ollama (local)
  - llama.cpp (local)
  - vLLM (local)
  - DMR (local)
- 🚀 Built with Rust for speed and reliability

## Installation

### From Source

```bash
cargo install --path .
```

### From Release Binaries

Download the latest release for your platform from the [Releases](https://github.com/ericcurtin/git-ditto/releases) page.

## Usage

1. Stage your changes:
   ```bash
   git add <files>
   ```

2. Run git-ditto:
   ```bash
   git-ditto
   ```

3. Review and edit the generated commit message in your editor

4. Save and close the editor to complete the commit

### Command-line Options

```bash
git-ditto [OPTIONS]

Options:
  -e, --endpoint <ENDPOINT>  AI endpoint to use [default: ollama]
                             [possible values: dmr, llamacpp, ollama, openrouter, openai, vllm]
      --url <URL>            API endpoint URL
      --api-key <API_KEY>    API key (for endpoints that require it)
  -m, --model <MODEL>        Model name to use
  -h, --help                 Print help
```

### Examples

**Using Ollama (default, local):**
```bash
git-ditto
```

**Using OpenAI:**
```bash
git-ditto --endpoint openai --api-key sk-... --model gpt-4o-mini
```

**Using OpenRouter:**
```bash
git-ditto --endpoint openrouter --api-key sk-... --model anthropic/claude-3.5-sonnet
```

**Using local llama.cpp server:**
```bash
git-ditto --endpoint llamacpp --url http://localhost:8080/v1/chat/completions --model llama-3.2
```

**Using vLLM:**
```bash
git-ditto --endpoint vllm --url http://localhost:8000/v1/chat/completions --model meta-llama/Llama-3.2-3B-Instruct
```

## Configuration

### Default Endpoints and Models

- **Ollama**: `http://localhost:11434/api/generate` (model: `llama3.2`)
- **OpenAI**: `https://api.openai.com/v1/chat/completions` (model: `gpt-4o-mini`)
- **OpenRouter**: `https://openrouter.ai/api/v1/chat/completions`
- **llama.cpp**: `http://localhost:8080/v1/chat/completions`
- **vLLM**: `http://localhost:8000/v1/chat/completions`
- **DMR**: `http://localhost:5000/v1/chat/completions`

You can override these defaults using the `--url` and `--model` options.

### Environment Variables

You can set up environment variables for convenience:

```bash
export GIT_DITTO_ENDPOINT=openai
export GIT_DITTO_API_KEY=sk-...
export GIT_DITTO_MODEL=gpt-4o-mini
export GIT_DITTO_URL=https://api.openai.com/v1/chat/completions  # Optional
```

## Development

### Building

```bash
cargo build
```

### Running Tests

```bash
cargo test
```

### Formatting

```bash
cargo fmt
```

### Linting

```bash
cargo clippy
```

## CI/CD

The project includes GitHub Actions workflows:

- **Build**: Runs on every push and PR to main, building and testing on Linux, macOS, and Windows
- **Release**: Creates binary releases for multiple platforms when a release is published

## License

MIT License - see [LICENSE](LICENSE) file for details.
