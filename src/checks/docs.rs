use super::{Category, Check, CheckResult, RepoContext};

pub fn checks() -> Vec<Check> {
    vec![
        Check { name: "Changelog",          category: Category::Documentation, weight: 1.5, run: check_changelog },
        Check { name: "Contributing guide", category: Category::Documentation, weight: 1.5, run: check_contributing },
        Check { name: "Code of conduct",    category: Category::Documentation, weight: 0.5, run: check_coc },
        Check { name: "Docs directory",     category: Category::Documentation, weight: 1.0, run: check_docs_dir },
    ]
}

fn check_changelog(ctx: &RepoContext) -> CheckResult {
    let candidates = [
        "CHANGELOG.md", "CHANGELOG.txt", "CHANGELOG.rst", "CHANGELOG",
        "CHANGES.md", "CHANGES.txt", "CHANGES",
        "HISTORY.md", "HISTORY.txt", "HISTORY",
        "RELEASES.md",
    ];

    match ctx.find_any_file(&candidates) {
        Some(p) => {
            let p = p.clone();
            let content = ctx.read_file(&p).unwrap_or_default();
            if content.len() < 100 {
                CheckResult::warn(0.5, "CHANGELOG exists but appears empty")
                    .with_suggestion("Document version history with dates and changes in CHANGELOG.md")
            } else {
                CheckResult::pass(format!("{} found and has content", p.display()))
            }
        }
        None => CheckResult::warn(0.0, "No CHANGELOG found")
            .with_suggestion("Add a CHANGELOG.md (see keepachangelog.com for formatting guidance)"),
    }
}

fn check_contributing(ctx: &RepoContext) -> CheckResult {
    let candidates = [
        "CONTRIBUTING.md", "CONTRIBUTING.txt", "CONTRIBUTING.rst", "CONTRIBUTING",
        ".github/CONTRIBUTING.md",
    ];

    let found = candidates.iter().any(|&name| ctx.has_file(name) || ctx.file_path_contains(name));

    if found {
        CheckResult::pass("CONTRIBUTING guide found")
    } else {
        CheckResult::warn(0.0, "No CONTRIBUTING guide found")
            .with_suggestion("Add a CONTRIBUTING.md explaining how to set up the dev environment, coding standards, and PR process")
    }
}

fn check_coc(ctx: &RepoContext) -> CheckResult {
    let candidates = [
        "CODE_OF_CONDUCT.md", "CODE_OF_CONDUCT.txt", "CODE_OF_CONDUCT",
        ".github/CODE_OF_CONDUCT.md",
    ];

    let found = candidates.iter().any(|&name| ctx.has_file(name) || ctx.file_path_contains(name));

    if found {
        CheckResult::pass("Code of conduct found")
    } else {
        CheckResult::warn(0.0, "No code of conduct found")
            .with_suggestion("Add a CODE_OF_CONDUCT.md (contributor-covenant.org provides a standard template)")
    }
}

fn check_docs_dir(ctx: &RepoContext) -> CheckResult {
    let has_docs = ctx.has_directory("docs") || ctx.has_directory("doc")
        || ctx.has_directory("documentation") || ctx.has_directory("wiki");

    let has_docs_site = ctx.has_file("mkdocs.yml") || ctx.has_file("mkdocs.yaml")
        || ctx.has_file("_config.yml")   // Jekyll / GitHub Pages
        || ctx.has_file("book.toml")     // mdBook
        || ctx.has_file("docusaurus.config.js") || ctx.has_file("docusaurus.config.ts");

    if has_docs && has_docs_site {
        CheckResult::pass("docs/ directory and documentation site config found")
    } else if has_docs {
        CheckResult::pass("docs/ directory found")
    } else if has_docs_site {
        CheckResult::pass("Documentation site configuration found")
    } else {
        CheckResult::warn(0.0, "No docs directory or documentation site found")
            .with_suggestion("Add a docs/ directory or set up a documentation site (mkdocs, mdBook, Docusaurus)")
    }
}
