mod analyzer;
mod checks;
mod detector;
mod report;
mod ai;

use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "repoman",
    about = "Repository maturity analyzer",
    long_about = "Analyzes a repository and scores it across README, license, tests, CI, security, and more.\n\
                  Optionally integrates with Claude or OpenAI for deeper analysis.",
    version
)]
struct Cli {
    /// Path to the repository to analyze (defaults to current directory)
    #[arg(default_value = ".")]
    path: PathBuf,

    /// AI provider for enhanced analysis
    #[arg(long, value_enum)]
    ai: Option<AiProvider>,

    /// API key for the AI provider (or set REPOMAN_API_KEY)
    #[arg(long, env = "REPOMAN_API_KEY")]
    api_key: Option<String>,

    /// AI model override (e.g. claude-opus-4-8, gpt-4o-mini)
    #[arg(long)]
    model: Option<String>,

    /// Output format
    #[arg(long, value_enum, default_value = "text")]
    format: OutputFormat,

    /// Show extra details for each check
    #[arg(short, long)]
    verbose: bool,
}

#[derive(clap::ValueEnum, Debug, Clone)]
enum AiProvider {
    Claude,
    Openai,
}

#[derive(clap::ValueEnum, Debug, Clone)]
enum OutputFormat {
    Text,
    Json,
    Markdown,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    let root = cli.path.canonicalize()
        .map_err(|_| anyhow::anyhow!("Path does not exist: {}", cli.path.display()))?;

    let ctx = analyzer::build_context(&root)?;
    let outcomes = analyzer::run_checks(&ctx);
    let mut summary = analyzer::summarize(&outcomes);
    summary.total_files = ctx.files.len();

    match cli.format {
        OutputFormat::Text     => report::print_text(&root, &ctx, &outcomes, &summary, cli.verbose),
        OutputFormat::Json     => report::print_json(&root, &ctx, &outcomes, &summary)?,
        OutputFormat::Markdown => report::print_markdown(&root, &ctx, &outcomes, &summary),
    }

    if let Some(provider) = cli.ai {
        let api_key = match cli.api_key {
            Some(k) => k,
            None => {
                eprintln!("Error: --ai requires --api-key or REPOMAN_API_KEY to be set");
                std::process::exit(1);
            }
        };

        let prompt = ai::build_prompt(&root, &ctx, &outcomes, &summary);

        let feedback = match provider {
            AiProvider::Claude => {
                let mut p = ai::claude::ClaudeProvider::new(api_key);
                if let Some(m) = cli.model { p = p.with_model(m); }
                p.analyze(&prompt).await?
            }
            AiProvider::Openai => {
                let mut p = ai::openai::OpenAiProvider::new(api_key);
                if let Some(m) = cli.model { p = p.with_model(m); }
                p.analyze(&prompt).await?
            }
        };

        report::print_ai_feedback(&feedback);
    }

    Ok(())
}
