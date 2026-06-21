use std::path::Path;
use colored::Colorize;
use crate::checks::{Category, CheckOutcome, Status};
use crate::analyzer::Summary;
use crate::checks::RepoContext;

// ── Terminal output ──────────────────────────────────────────────────────────

pub fn print_text(root: &Path, ctx: &RepoContext, outcomes: &[CheckOutcome], summary: &Summary, verbose: bool) {
    let divider = "═".repeat(60);
    println!("{}", divider.bright_black());
    println!("{}", "  repoman  —  Repository Maturity Report".bold());
    println!("{}", divider.bright_black());
    println!();
    println!("  {}  {}", "Path:".bright_black(), root.display());
    if !ctx.languages.is_empty() {
        let langs: Vec<String> = ctx.languages.iter().take(4).map(|l| l.name()).collect();
        println!("  {}  {}", "Languages:".bright_black(), langs.join(", "));
    }
    println!("  {}  {}", "Files:".bright_black(), ctx.files.len());
    println!();

    // Category table
    println!("{}", "  Category            Score   Status".bold());
    println!("{}", "  ─────────────────────────────────────────────────────".bright_black());

    for cs in &summary.category_scores {
        let pct = (cs.score * 100.0) as u32;
        let bar = score_bar(cs.score, 8);
        let label = format!("{:<18}", cs.category.label());

        let (colored_label, colored_bar) = match pct {
            80..=100 => (label.green().to_string(),  bar.green().to_string()),
            50..=79  => (label.yellow().to_string(), bar.yellow().to_string()),
            _        => (label.red().to_string(),    bar.red().to_string()),
        };
        println!("  {}  {}  {:>3}%", colored_label, colored_bar, pct);
    }

    println!();
    let pct = (summary.overall_score * 100.0) as u32;
    let overall_str = format!("  Overall: {}%  —  {}", pct, summary.maturity_level);
    println!("{}", match pct {
        80..=100 => overall_str.green().bold().to_string(),
        50..=79  => overall_str.yellow().bold().to_string(),
        _        => overall_str.red().bold().to_string(),
    });
    println!("{}", "  ─────────────────────────────────────────────────────".bright_black());
    println!();

    // Check details grouped by category
    let mut current_cat: Option<Category> = None;
    for outcome in outcomes {
        if current_cat != Some(outcome.category) {
            current_cat = Some(outcome.category);
            println!("  {}", format!("[{}]", outcome.category.label()).bold());
        }

        let icon = match outcome.result.status {
            Status::Pass => "✓".green().to_string(),
            Status::Warn => "⚠".yellow().to_string(),
            Status::Fail => "✗".red().to_string(),
        };
        println!("    {} {}", icon, outcome.result.message);

        if verbose {
            for d in &outcome.result.details {
                println!("       {}", d.bright_black());
            }
        }
    }
    println!();

    // Suggestions
    if !summary.top_suggestions.is_empty() {
        println!("{}", "  Suggestions:".bold());
        for (i, s) in summary.top_suggestions.iter().enumerate() {
            println!("  {}. {}", i + 1, s);
        }
        println!();
    }
}

// ── JSON output ───────────────────────────────────────────────────────────────

pub fn print_json(_root: &Path, _ctx: &RepoContext, outcomes: &[CheckOutcome], summary: &Summary) -> anyhow::Result<()> {
    let output = serde_json::json!({
        "summary": summary,
        "checks": outcomes,
    });
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}

// ── Markdown output ───────────────────────────────────────────────────────────

pub fn print_markdown(root: &Path, ctx: &RepoContext, outcomes: &[CheckOutcome], summary: &Summary) {
    let pct = (summary.overall_score * 100.0) as u32;
    println!("# Repository Maturity Report");
    println!();
    println!("**Path:** `{}`  ", root.display());
    if !ctx.languages.is_empty() {
        let langs: Vec<String> = ctx.languages.iter().take(4).map(|l| l.name()).collect();
        println!("**Languages:** {}  ", langs.join(", "));
    }
    println!("**Files:** {}  ", ctx.files.len());
    println!("**Overall:** {}% — {}  ", pct, summary.maturity_level);
    println!();

    println!("## Category Scores");
    println!();
    println!("| Category | Score | Grade |");
    println!("|----------|------:|-------|");
    for cs in &summary.category_scores {
        let grade = grade_label(cs.score);
        println!("| {} | {}% | {} |", cs.category.label(), (cs.score * 100.0) as u32, grade);
    }
    println!();

    println!("## Check Details");
    println!();

    let mut current_cat: Option<Category> = None;
    for outcome in outcomes {
        if current_cat != Some(outcome.category) {
            current_cat = Some(outcome.category);
            println!("### {}", outcome.category.label());
            println!();
        }
        let icon = match outcome.result.status {
            Status::Pass => "✅",
            Status::Warn => "⚠️",
            Status::Fail => "❌",
        };
        println!("- {} **{}**: {}", icon, outcome.name, outcome.result.message);
        for d in &outcome.result.details {
            println!("  - _{d}_");
        }
    }
    println!();

    if !summary.top_suggestions.is_empty() {
        println!("## Suggestions");
        println!();
        for (i, s) in summary.top_suggestions.iter().enumerate() {
            println!("{}. {}", i + 1, s);
        }
        println!();
    }
}

// ── AI feedback ───────────────────────────────────────────────────────────────

pub fn print_ai_feedback(feedback: &str) {
    println!();
    println!("{}", "  AI Analysis  ".bold().on_bright_black());
    println!("{}", "  ─────────────────────────────────────────────────────".bright_black());
    for line in feedback.lines() {
        println!("  {line}");
    }
    println!();
}

// ── Helpers ────────────────────────────────────────────────────────────────────

fn score_bar(score: f32, width: usize) -> String {
    let filled = ((score * width as f32).round() as usize).min(width);
    let empty = width - filled;
    format!("{}{}", "█".repeat(filled), "░".repeat(empty))
}

fn grade_label(score: f32) -> &'static str {
    match (score * 100.0) as u32 {
        90..=100 => "A",
        80..=89  => "B",
        70..=79  => "C",
        60..=69  => "D",
        _        => "F",
    }
}
