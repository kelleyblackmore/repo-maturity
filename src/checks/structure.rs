use super::{Category, Check, CheckResult, RepoContext};
use crate::detector::Language;

pub fn checks() -> Vec<Check> {
    vec![
        Check { name: "Source directory",        category: Category::Structure, weight: 1.5, run: check_source_dir },
        Check { name: "Language conventions",    category: Category::Structure, weight: 1.5, run: check_conventions },
    ]
}

fn check_source_dir(ctx: &RepoContext) -> CheckResult {
    let src_dirs = ["src", "lib", "pkg", "cmd", "app", "core", "source"];
    let found: Vec<_> = src_dirs.iter().filter(|&&d| ctx.has_directory(d)).collect();

    if !found.is_empty() {
        return CheckResult::pass(format!("Source organized in: {}/", found.iter().map(|s| **s).collect::<Vec<_>>().join(", ")));
    }

    // Python: a root-level directory containing __init__.py is a valid package layout
    // (both flat-layout and src-layout are accepted by PEP 517/518).
    if ctx.languages.contains(&Language::Python) {
        let has_manifest = ctx.has_file("pyproject.toml") || ctx.has_file("setup.py") || ctx.has_file("setup.cfg");
        let has_root_package = ctx.files.iter().any(|f| {
            f.components().count() == 2
                && f.file_name().and_then(|n| n.to_str()).map(|n| n == "__init__.py").unwrap_or(false)
        });
        if has_manifest && has_root_package {
            return CheckResult::pass("Python flat-layout: package at repo root (valid PEP 517)");
        }
    }

    // JS/TS mono-repo or single-file tools are fine at root
    if ctx.languages.contains(&Language::JavaScript) || ctx.languages.contains(&Language::TypeScript) {
        if ctx.has_file("package.json") {
            let root_js = ctx.files.iter().filter(|f| {
                f.components().count() == 1
                    && f.extension().and_then(|e| e.to_str())
                        .map(|e| matches!(e, "js" | "ts" | "mjs" | "cjs" | "mts")).unwrap_or(false)
            }).count();
            if root_js <= 3 {
                return CheckResult::pass("JS/TS project: source in root (single-file or bundled output)");
            }
        }
    }

    // Count root-level source files as a last resort signal
    let root_source_files = ctx.files.iter().filter(|f| {
        f.components().count() == 1
            && f.extension().and_then(|e| e.to_str())
                .map(|e| matches!(e, "rs" | "py" | "go" | "js" | "ts" | "java" | "cs" | "cpp" | "c"))
                .unwrap_or(false)
    }).count();

    if root_source_files > 5 {
        CheckResult::warn(0.4, format!("{root_source_files} source files in root with no src/ directory"))
            .with_suggestion("Consider organizing source files into a src/ or lib/ directory")
    } else {
        CheckResult::warn(0.6, "No standard source directory found; project may be small or non-standard")
    }
}

fn check_conventions(ctx: &RepoContext) -> CheckResult {
    if ctx.languages.is_empty() {
        return CheckResult::warn(0.5, "Could not detect project language");
    }

    let primary = &ctx.languages[0];
    let mut score = 0.0f32;
    let mut passed = vec![];
    let mut missing = vec![];

    match primary {
        Language::Rust => {
            check_convention(ctx.has_file("Cargo.toml"),       "Cargo.toml",          &mut score, &mut passed, &mut missing);
            check_convention(ctx.has_directory("src"),         "src/ directory",       &mut score, &mut passed, &mut missing);
            let has_tests = ctx.has_directory("tests") || ctx.files.iter().any(|f| {
                ctx.read_file(f).map(|c| c.contains("#[test]")).unwrap_or(false)
            });
            check_convention(has_tests, "test coverage", &mut score, &mut passed, &mut missing);
        }
        Language::Go => {
            check_convention(ctx.has_file("go.mod"),           "go.mod",              &mut score, &mut passed, &mut missing);
            check_convention(ctx.has_directory("cmd") || ctx.has_directory("pkg"),
                             "cmd/ or pkg/ layout",            &mut score, &mut passed, &mut missing);
            check_convention(ctx.files.iter().any(|f| {
                f.file_name().and_then(|n| n.to_str()).map(|n| n.ends_with("_test.go")).unwrap_or(false)
            }), "_test.go files", &mut score, &mut passed, &mut missing);
        }
        Language::Python => {
            check_convention(ctx.has_file("pyproject.toml") || ctx.has_file("setup.py") || ctx.has_file("setup.cfg"),
                             "Python package manifest", &mut score, &mut passed, &mut missing);
            check_convention(ctx.has_directory("src") || ctx.files.iter().any(|f| {
                f.file_name().and_then(|n| n.to_str()).map(|n| n == "__init__.py").unwrap_or(false)
            }), "package structure", &mut score, &mut passed, &mut missing);
            check_convention(ctx.has_directory("tests") || ctx.files.iter().any(|f| {
                f.file_name().and_then(|n| n.to_str()).map(|n| n.starts_with("test_")).unwrap_or(false)
            }), "tests/ directory or test_*.py", &mut score, &mut passed, &mut missing);
        }
        Language::JavaScript | Language::TypeScript => {
            check_convention(ctx.has_file("package.json"), "package.json",            &mut score, &mut passed, &mut missing);
            check_convention(ctx.has_directory("src") || ctx.has_directory("lib"),
                             "src/ or lib/ directory",         &mut score, &mut passed, &mut missing);
            check_convention(ctx.files.iter().any(|f| {
                let s = RepoContext::path_str(f);
                s.contains(".test.") || s.contains(".spec.") || s.contains("__tests__")
            }), "test files", &mut score, &mut passed, &mut missing);
        }
        Language::Java | Language::Kotlin => {
            check_convention(ctx.has_file("pom.xml") || ctx.has_file("build.gradle") || ctx.has_file("build.gradle.kts"),
                             "build manifest",                 &mut score, &mut passed, &mut missing);
            check_convention(ctx.file_path_contains("src/main"),
                             "src/main layout",                &mut score, &mut passed, &mut missing);
            check_convention(ctx.file_path_contains("src/test"),
                             "src/test layout",                &mut score, &mut passed, &mut missing);
        }
        Language::Ruby => {
            check_convention(ctx.has_file("Gemfile"),          "Gemfile",             &mut score, &mut passed, &mut missing);
            check_convention(ctx.has_file("Rakefile"),         "Rakefile",            &mut score, &mut passed, &mut missing);
            check_convention(ctx.has_directory("lib"),         "lib/ directory",      &mut score, &mut passed, &mut missing);
            check_convention(ctx.has_directory("spec") || ctx.has_directory("test"),
                             "spec/ or test/",                 &mut score, &mut passed, &mut missing);
        }
        _ => {
            return CheckResult::warn(0.5, format!("No convention checks for {:?}", primary));
        }
    }

    let total = (passed.len() + missing.len()) as f32;
    let final_score = if total > 0.0 { score / total } else { 0.5 };

    let mut result = if final_score >= 0.8 {
        CheckResult::pass(format!("Follows {:?} project conventions", primary))
    } else if final_score >= 0.4 {
        CheckResult::warn(final_score, format!("Partially follows {:?} conventions", primary))
    } else {
        CheckResult::fail(format!("Does not follow standard {:?} project layout", primary))
    };

    for p in &passed { result = result.with_detail(format!("✓ {p}")); }
    for m in &missing { result = result.with_suggestion(format!("Add {m}")); }
    result
}

fn check_convention(present: bool, label: &str, score: &mut f32, passed: &mut Vec<String>, missing: &mut Vec<String>) {
    if present {
        *score += 1.0;
        passed.push(label.to_string());
    } else {
        missing.push(label.to_string());
    }
}
