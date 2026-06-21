pub mod claude;
pub mod openai;

use std::path::Path;
use crate::analyzer::Summary;
use crate::checks::{CheckOutcome, Status};
use crate::checks::RepoContext;

pub fn build_prompt(root: &Path, ctx: &RepoContext, outcomes: &[CheckOutcome], summary: &Summary) -> String {
    let langs: Vec<String> = ctx.languages.iter().take(5).map(|l| l.name()).collect();

    let mut check_lines = String::new();
    for o in outcomes {
        let status = match o.result.status {
            Status::Pass => "PASS",
            Status::Warn => "WARN",
            Status::Fail => "FAIL",
        };
        check_lines.push_str(&format!(
            "  [{status}] {} (score: {:.0}%): {}\n",
            o.name,
            o.result.score * 100.0,
            o.result.message
        ));
    }

    let pct = (summary.overall_score * 100.0) as u32;

    // Optionally include a README snippet for the AI
    let readme_snippet = {
        let candidates = ["README.md", "README.rst", "README.txt", "README"];
        candidates.iter()
            .find_map(|&name| ctx.find_file(name))
            .and_then(|p| ctx.read_file(p))
            .map(|content| {
                let preview: String = content.chars().take(1500).collect();
                format!("\n\nREADME preview (first 1500 chars):\n---\n{preview}\n---")
            })
            .unwrap_or_default()
    };

    format!(
        r#"You are an expert software engineering consultant reviewing a code repository for production readiness.

Repository: {root}
Primary language(s): {langs}
Total files: {files}
Overall maturity score: {pct}% ({level})

Automated check results:
{check_lines}{readme_snippet}

Please provide a concise expert analysis (max 400 words) covering:
1. **Overall assessment** — what maturity stage is this project at and why?
2. **Strengths** — what does this repo do well?
3. **Critical gaps** — what are the 2-3 most important things missing for production readiness?
4. **Recommended next steps** — specific, actionable improvements in priority order

Be direct and specific. Assume the reader is a developer who wants honest feedback."#,
        root = root.display(),
        langs = langs.join(", "),
        files = ctx.files.len(),
        pct = pct,
        level = summary.maturity_level,
        check_lines = check_lines,
        readme_snippet = readme_snippet,
    )
}
