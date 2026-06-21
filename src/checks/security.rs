use super::{Category, Check, CheckResult, RepoContext};

pub fn checks() -> Vec<Check> {
    vec![
        Check { name: "Gitignore",          category: Category::Security, weight: 1.5, run: check_gitignore },
        Check { name: "Security policy",    category: Category::Security, weight: 1.0, run: check_security_policy },
        Check { name: "Dependency updates", category: Category::Security, weight: 0.5, run: check_dependabot },
    ]
}

fn check_gitignore(ctx: &RepoContext) -> CheckResult {
    match ctx.find_file(".gitignore") {
        None => CheckResult::fail("No .gitignore file found")
            .with_suggestion("Add a .gitignore — gitignore.io can generate one for your stack"),
        Some(path) => {
            let path = path.clone();
            let content = match ctx.read_file(&path) {
                Some(c) => c,
                None => return CheckResult::warn(0.5, ".gitignore exists but could not be read"),
            };
            let lines: Vec<_> = content.lines()
                .filter(|l| !l.trim().is_empty() && !l.trim().starts_with('#'))
                .collect();

            if lines.is_empty() {
                CheckResult::warn(0.3, ".gitignore exists but is empty or comment-only")
                    .with_suggestion("Populate .gitignore with patterns for your build outputs and IDE files")
            } else if lines.len() < 5 {
                CheckResult::warn(0.6, format!(".gitignore exists but has only {} entries", lines.len()))
                    .with_suggestion("Expand .gitignore to cover build artifacts and editor files")
            } else {
                let has_env = content.contains(".env");
                let mut r = CheckResult::pass(format!(".gitignore has {} entries", lines.len()));
                if !has_env {
                    r = r.with_suggestion("Consider adding .env to .gitignore to prevent secrets leaking");
                }
                r
            }
        }
    }
}

fn check_security_policy(ctx: &RepoContext) -> CheckResult {
    let candidates = ["SECURITY.md", "SECURITY.txt", "SECURITY", ".github/SECURITY.md"];
    let found = candidates.iter().any(|&name| ctx.has_file(name) || ctx.file_path_contains(name));

    if found {
        CheckResult::pass("SECURITY.md / security policy found")
    } else {
        CheckResult::warn(0.0, "No security policy (SECURITY.md) found")
            .with_suggestion("Add a SECURITY.md explaining how to report vulnerabilities responsibly")
    }
}

fn check_dependabot(ctx: &RepoContext) -> CheckResult {
    let has_dependabot = ctx.file_path_contains(".github/dependabot.yml")
        || ctx.file_path_contains(".github/dependabot.yaml");
    let has_renovate = ctx.has_file("renovate.json") || ctx.has_file("renovate.json5")
        || ctx.file_path_contains(".github/renovate.json");

    if has_dependabot {
        CheckResult::pass("Dependabot configured for automated dependency updates")
    } else if has_renovate {
        CheckResult::pass("Renovate configured for automated dependency updates")
    } else {
        CheckResult::warn(0.0, "No automated dependency update configuration found")
            .with_suggestion("Add .github/dependabot.yml or renovate.json to keep dependencies up to date")
    }
}
