use super::{Category, Check, CheckResult, RepoContext};

pub fn checks() -> Vec<Check> {
    vec![
        Check { name: "README exists",          category: Category::Readme, weight: 2.0, run: check_exists },
        Check { name: "README has content",     category: Category::Readme, weight: 1.5, run: check_content },
        Check { name: "README installation",    category: Category::Readme, weight: 1.0, run: check_installation },
        Check { name: "README usage examples",  category: Category::Readme, weight: 1.0, run: check_usage },
    ]
}

const CANDIDATES: &[&str] = &[
    "README.md", "README.rst", "README.txt", "README.adoc", "README",
];

fn check_exists(ctx: &RepoContext) -> CheckResult {
    match ctx.find_any_file(CANDIDATES) {
        Some(p) => CheckResult::pass(format!("{} found", p.display())),
        None => CheckResult::fail("No README file found")
            .with_suggestion("Add a README.md describing what the project does"),
    }
}

fn check_content(ctx: &RepoContext) -> CheckResult {
    let path = match ctx.find_any_file(CANDIDATES) {
        Some(p) => p.clone(),
        None => return CheckResult::fail("No README to check"),
    };
    let content = match ctx.read_file(&path) {
        Some(c) => c,
        None => return CheckResult::fail("Could not read README"),
    };
    let len = content.len();
    let lines = content.lines().count();

    if len < 100 {
        CheckResult::fail("README is nearly empty (< 100 bytes)")
            .with_suggestion("Expand your README with a project description, installation steps, and usage examples")
    } else if len < 500 {
        CheckResult::warn(0.5, format!("README is minimal ({len} bytes, {lines} lines)"))
            .with_suggestion("Consider expanding the README with more details")
    } else {
        CheckResult::pass(format!("README has good content ({len} bytes, {lines} lines)"))
    }
}

fn check_installation(ctx: &RepoContext) -> CheckResult {
    let path = match ctx.find_any_file(CANDIDATES) {
        Some(p) => p.clone(),
        None => return CheckResult::fail("No README to check"),
    };
    let content = match ctx.read_file(&path) {
        Some(c) => c.to_lowercase(),
        None => return CheckResult::fail("Could not read README"),
    };

    let keywords = ["install", "setup", "getting started", "prerequisites", "requirements"];
    if keywords.iter().any(|kw| content.contains(kw)) {
        CheckResult::pass("README contains installation/setup instructions")
    } else {
        CheckResult::fail("README has no installation instructions")
            .with_suggestion("Add an ## Installation or ## Getting Started section")
    }
}

fn check_usage(ctx: &RepoContext) -> CheckResult {
    let path = match ctx.find_any_file(CANDIDATES) {
        Some(p) => p.clone(),
        None => return CheckResult::fail("No README to check"),
    };
    let content = match ctx.read_file(&path) {
        Some(c) => c.to_lowercase(),
        None => return CheckResult::fail("Could not read README"),
    };

    let keywords = ["usage", "example", "quick start", "how to use", "```"];
    if keywords.iter().any(|kw| content.contains(kw)) {
        CheckResult::pass("README contains usage examples")
    } else {
        CheckResult::fail("README has no usage examples")
            .with_suggestion("Add a ## Usage section with code examples")
    }
}
