use super::{Category, Check, CheckResult, RepoContext};
use crate::detector::Language;

pub fn checks() -> Vec<Check> {
    vec![
        Check { name: "Test files exist",     category: Category::Testing, weight: 2.0, run: check_test_files },
        Check { name: "Test configuration",   category: Category::Testing, weight: 1.5, run: check_test_config },
        Check { name: "Coverage tooling",     category: Category::Testing, weight: 0.5, run: check_coverage },
    ]
}

fn check_test_files(ctx: &RepoContext) -> CheckResult {
    let has_test_dir = ctx.has_directory("tests")
        || ctx.has_directory("test")
        || ctx.has_directory("spec")
        || ctx.has_directory("__tests__")
        || ctx.has_directory("test_suite");

    let lang_specific = ctx.languages.iter().any(|lang| match lang {
        Language::Rust => {
            ctx.files.iter().any(|f| {
                if let Some(content) = ctx.read_file(f) {
                    content.contains("#[test]") || content.contains("#[cfg(test)]")
                } else {
                    false
                }
            })
        }
        Language::Python => {
            ctx.files.iter().any(|f| {
                f.file_name().and_then(|n| n.to_str())
                    .map(|n| n.starts_with("test_") || n.ends_with("_test.py"))
                    .unwrap_or(false)
            })
        }
        Language::JavaScript | Language::TypeScript => {
            ctx.files.iter().any(|f| {
                let s = RepoContext::path_str(f);
                s.contains(".test.") || s.contains(".spec.")
                    || s.contains("__tests__")
            })
        }
        Language::Go => {
            ctx.files.iter().any(|f| {
                f.file_name().and_then(|n| n.to_str())
                    .map(|n| n.ends_with("_test.go"))
                    .unwrap_or(false)
            })
        }
        Language::Ruby => {
            ctx.has_directory("spec") || ctx.has_directory("test")
        }
        Language::Java | Language::Kotlin => {
            ctx.file_path_contains("src/test")
        }
        _ => false,
    });

    if has_test_dir || lang_specific {
        let mut r = CheckResult::pass("Test files detected");
        if has_test_dir {
            r = r.with_detail("Dedicated test directory found");
        }
        r
    } else {
        CheckResult::fail("No test files or directories detected")
            .with_suggestion("Add tests — they are one of the most important signals of a mature project")
    }
}

fn check_test_config(ctx: &RepoContext) -> CheckResult {
    let config_files = [
        "pytest.ini", "setup.cfg", "pyproject.toml",  // Python
        "jest.config.js", "jest.config.ts", "jest.config.mjs", "vitest.config.ts", // JS/TS
        ".rspec", "spec_helper.rb",                   // Ruby
        "mocha.opts", ".mocharc.yml", ".mocharc.js",  // Mocha
        "phpunit.xml",                                 // PHP
        "karma.conf.js",                              // Karma
    ];

    let found: Vec<_> = config_files.iter()
        .filter(|&&name| ctx.has_file(name))
        .collect();

    // Rust and Go don't need separate test config
    let has_rust = ctx.languages.contains(&Language::Rust);
    let has_go = ctx.languages.contains(&Language::Go);

    if !found.is_empty() {
        CheckResult::pass(format!("Test configuration found: {}", found.iter().map(|s| **s).collect::<Vec<_>>().join(", ")))
    } else if has_rust {
        CheckResult::pass("Rust: tests run via `cargo test` (no extra config needed)")
    } else if has_go {
        CheckResult::pass("Go: tests run via `go test` (no extra config needed)")
    } else {
        CheckResult::warn(0.3, "No test runner configuration found")
            .with_suggestion("Add a test configuration file (e.g. pytest.ini, jest.config.js)")
    }
}

fn check_coverage(ctx: &RepoContext) -> CheckResult {
    let coverage_files = [
        ".coveragerc", "coverage.ini",  // Python coverage
        ".nycrc", ".nycrc.json", "nyc.config.js",  // Istanbul/NYC
        "codecov.yml", ".codecov.yml",  // Codecov
        ".coveralls.yml",               // Coveralls
    ];

    let found: Vec<_> = coverage_files.iter()
        .filter(|&&name| ctx.has_file(name))
        .collect();

    // Check for coverage in CI
    let has_coverage_in_ci = ctx.files.iter().any(|f| {
        if RepoContext::path_str(f).contains(".github/workflows") {
            ctx.read_file(f).map(|c| {
                let lower = c.to_lowercase();
                lower.contains("coverage") || lower.contains("codecov") || lower.contains("coveralls")
            }).unwrap_or(false)
        } else {
            false
        }
    });

    if !found.is_empty() || has_coverage_in_ci {
        CheckResult::pass("Coverage tooling detected")
    } else {
        CheckResult::warn(0.0, "No coverage tooling configured")
            .with_suggestion("Add code coverage reporting (e.g. codecov, coveralls)")
    }
}
