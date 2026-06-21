use std::path::Path;
use walkdir::WalkDir;
use crate::checks::{Check, CheckOutcome, RepoContext};
use crate::detector;

const SKIP_DIRS: &[&str] = &[
    ".git", "node_modules", "target", "__pycache__",
    ".tox", "venv", ".venv", ".mypy_cache",
    ".gradle", ".idea", ".vscode", ".cache",
];

pub fn build_context(root: &Path) -> anyhow::Result<RepoContext> {
    let files = collect_files(root);
    let languages = detector::detect(&files);
    Ok(RepoContext { root: root.to_path_buf(), files, languages })
}

fn collect_files(root: &Path) -> Vec<std::path::PathBuf> {
    WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            if !e.file_type().is_dir() {
                return true;
            }
            let name = e.file_name().to_string_lossy();
            !SKIP_DIRS.contains(&name.as_ref())
        })
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.path().strip_prefix(root).ok().map(|p| p.to_path_buf()))
        .collect()
}

fn all_checks() -> Vec<Check> {
    let mut checks = Vec::new();
    checks.extend(crate::checks::readme::checks());
    checks.extend(crate::checks::license::checks());
    checks.extend(crate::checks::tests::checks());
    checks.extend(crate::checks::build::checks());
    checks.extend(crate::checks::ci::checks());
    checks.extend(crate::checks::structure::checks());
    checks.extend(crate::checks::security::checks());
    checks.extend(crate::checks::docs::checks());
    checks
}

pub fn run_checks(ctx: &RepoContext) -> Vec<CheckOutcome> {
    all_checks()
        .into_iter()
        .map(|check| {
            let result = (check.run)(ctx);
            CheckOutcome {
                name: check.name.to_string(),
                category: check.category,
                weight: check.weight,
                result,
            }
        })
        .collect()
}

#[derive(Debug, serde::Serialize)]
pub struct Summary {
    pub overall_score: f32,
    pub maturity_level: &'static str,
    pub category_scores: Vec<CategoryScore>,
    pub total_files: usize,
    pub top_suggestions: Vec<String>,
}

#[derive(Debug, serde::Serialize)]
pub struct CategoryScore {
    pub category: crate::checks::Category,
    pub score: f32,
    pub weight_total: f32,
}

pub fn summarize(outcomes: &[CheckOutcome]) -> Summary {
    use std::collections::HashMap;
    use crate::checks::Category;

    let mut cat_weighted_score: HashMap<Category, (f32, f32)> = HashMap::new();

    for o in outcomes {
        let entry = cat_weighted_score.entry(o.category).or_insert((0.0, 0.0));
        entry.0 += o.result.score * o.weight;
        entry.1 += o.weight;
    }

    let category_scores: Vec<CategoryScore> = {
        let mut cats: Vec<Category> = cat_weighted_score.keys().cloned().collect();
        cats.sort_by_key(|c| format!("{:?}", c));
        cats.into_iter().map(|cat| {
            let (ws, wt) = cat_weighted_score[&cat];
            CategoryScore { category: cat, score: if wt > 0.0 { ws / wt } else { 0.0 }, weight_total: wt }
        }).collect()
    };

    let (total_ws, total_w) = cat_weighted_score.values()
        .fold((0.0f32, 0.0f32), |(ws, wt), (s, t)| (ws + s, wt + t));
    let overall_score = if total_w > 0.0 { total_ws / total_w } else { 0.0 };

    let maturity_level = match overall_score {
        s if s >= 0.80 => "Production-Ready",
        s if s >= 0.60 => "Established",
        s if s >= 0.40 => "Maturing",
        s if s >= 0.20 => "Developing",
        _              => "Nascent",
    };

    // Collect all suggestions, prioritized by weight of the failing check
    let mut suggestions: Vec<(f32, &str)> = outcomes.iter()
        .flat_map(|o| {
            o.result.suggestions.iter().map(move |s| (o.weight, s.as_str()))
        })
        .collect();
    suggestions.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    suggestions.dedup_by_key(|s| s.1);
    let top_suggestions = suggestions.into_iter().take(8).map(|(_, s)| s.to_string()).collect();

    let total_files = 0; // overwritten by caller with ctx.files.len()

    Summary { overall_score, maturity_level, category_scores, total_files, top_suggestions }
}
