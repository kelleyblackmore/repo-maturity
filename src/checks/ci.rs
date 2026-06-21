use super::{Category, Check, CheckResult, RepoContext};

pub fn checks() -> Vec<Check> {
    vec![
        Check { name: "CI configuration",  category: Category::Ci, weight: 2.0, run: check_ci_exists },
        Check { name: "CI runs tests",     category: Category::Ci, weight: 1.5, run: check_ci_tests },
        Check { name: "Container support", category: Category::Ci, weight: 0.5, run: check_containers },
    ]
}

fn find_ci_files(ctx: &RepoContext) -> Vec<String> {
    let mut found = vec![];

    if ctx.file_path_contains(".github/workflows") {
        let count = ctx.files.iter()
            .filter(|f| RepoContext::path_str(f).contains(".github/workflows"))
            .filter(|f| {
                f.extension().and_then(|e| e.to_str())
                    .map(|e| e == "yml" || e == "yaml")
                    .unwrap_or(false)
            })
            .count();
        if count > 0 {
            found.push(format!("GitHub Actions ({count} workflow(s))"));
        }
    }
    if ctx.has_file(".gitlab-ci.yml") || ctx.has_file(".gitlab-ci.yaml") {
        found.push("GitLab CI".into());
    }
    if ctx.has_file("Jenkinsfile") {
        found.push("Jenkins".into());
    }
    if ctx.file_path_contains(".circleci") {
        found.push("CircleCI".into());
    }
    if ctx.has_file(".travis.yml") {
        found.push("Travis CI".into());
    }
    if ctx.has_file(".appveyor.yml") || ctx.has_file("appveyor.yml") {
        found.push("AppVeyor".into());
    }
    if ctx.has_file("azure-pipelines.yml") {
        found.push("Azure Pipelines".into());
    }
    if ctx.has_file("bitbucket-pipelines.yml") {
        found.push("Bitbucket Pipelines".into());
    }
    if ctx.has_file(".drone.yml") || ctx.has_file(".drone.yaml") {
        found.push("Drone CI".into());
    }
    if ctx.has_file("Makefile") || ctx.has_file("makefile") {
        // Not really CI, handled elsewhere
    }
    found
}

fn check_ci_exists(ctx: &RepoContext) -> CheckResult {
    let found = find_ci_files(ctx);
    if found.is_empty() {
        CheckResult::fail("No CI configuration found")
            .with_suggestion("Add CI (e.g. .github/workflows/ci.yml) to automatically run tests on every push")
    } else {
        CheckResult::pass(format!("CI configured: {}", found.join(", ")))
    }
}

fn check_ci_tests(ctx: &RepoContext) -> CheckResult {
    // Read all CI config files and check for test invocations
    let ci_files: Vec<_> = ctx.files.iter().filter(|f| {
        let s = RepoContext::path_str(f);
        s.contains(".github/workflows") || s.ends_with(".travis.yml")
            || s.ends_with(".gitlab-ci.yml") || s.ends_with(".gitlab-ci.yaml")
            || s.ends_with("Jenkinsfile") || s.ends_with("azure-pipelines.yml")
    }).collect();

    if ci_files.is_empty() {
        return CheckResult::fail("No CI config to inspect for test steps");
    }

    let test_keywords = ["test", "pytest", "jest", "cargo test", "go test",
                         "npm test", "yarn test", "bundle exec rspec", "phpunit", "tox"];

    let runs_tests = ci_files.iter().any(|f| {
        ctx.read_file(f).map(|content| {
            let lower = content.to_lowercase();
            test_keywords.iter().any(|kw| lower.contains(kw))
        }).unwrap_or(false)
    });

    if runs_tests {
        CheckResult::pass("CI configuration runs tests")
    } else {
        CheckResult::warn(0.3, "CI configuration found but no test step detected")
            .with_suggestion("Add a test step to your CI configuration")
    }
}

fn check_containers(ctx: &RepoContext) -> CheckResult {
    let has_dockerfile = ctx.has_file("Dockerfile") || ctx.has_file("dockerfile")
        || ctx.files.iter().any(|f| {
            f.file_name().and_then(|n| n.to_str())
                .map(|n| n.starts_with("Dockerfile.") || n.starts_with("dockerfile."))
                .unwrap_or(false)
        });
    let has_compose = ctx.has_file("docker-compose.yml") || ctx.has_file("docker-compose.yaml")
        || ctx.has_file("compose.yml") || ctx.has_file("compose.yaml");

    match (has_dockerfile, has_compose) {
        (true, true) => CheckResult::pass("Dockerfile and docker-compose present"),
        (true, false) => CheckResult::pass("Dockerfile present")
            .with_detail("Consider adding docker-compose.yml for local development"),
        (false, true) => CheckResult::pass("docker-compose.yml present"),
        (false, false) => CheckResult::warn(0.0, "No container configuration found")
            .with_suggestion("A Dockerfile makes the project easy to build and run anywhere"),
    }
}
