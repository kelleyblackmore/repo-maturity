use super::{Category, Check, CheckResult, RepoContext};

pub fn checks() -> Vec<Check> {
    vec![
        Check { name: "Package manifest",  category: Category::Build, weight: 1.5, run: check_manifest },
        Check { name: "Build tool",        category: Category::Build, weight: 1.5, run: check_build_tool },
        Check { name: "Dev setup guide",   category: Category::Build, weight: 1.0, run: check_dev_setup },
    ]
}

fn check_manifest(ctx: &RepoContext) -> CheckResult {
    let manifests = [
        ("Cargo.toml",       "Rust/Cargo"),
        ("package.json",     "Node.js/npm"),
        ("go.mod",           "Go modules"),
        ("pom.xml",          "Java/Maven"),
        ("build.gradle",     "Java/Gradle"),
        ("build.gradle.kts", "Kotlin/Gradle"),
        ("pyproject.toml",   "Python/PEP 517"),
        ("setup.py",         "Python/setuptools"),
        ("setup.cfg",        "Python/setuptools"),
        ("Gemfile",          "Ruby/Bundler"),
        ("composer.json",    "PHP/Composer"),
        ("pubspec.yaml",     "Dart/Flutter"),
        ("Package.swift",    "Swift Package Manager"),
        ("mix.exs",          "Elixir/Mix"),
        ("cabal.project",    "Haskell/Cabal"),
        ("stack.yaml",       "Haskell/Stack"),
        ("CMakeLists.txt",   "C/C++/CMake"),
        ("meson.build",      "C/C++/Meson"),
        ("Makefile.am",      "Autotools"),
        ("conanfile.txt",    "C/C++/Conan"),
        ("vcpkg.json",       "C/C++/vcpkg"),
        ("Podfile",          "iOS/CocoaPods"),
    ];

    let mut seen = std::collections::HashSet::new();
    let found: Vec<&str> = manifests.iter()
        .filter(|(name, _)| ctx.has_file(name))
        .map(|(_, label)| *label)
        .filter(|label| seen.insert(*label))
        .collect();

    if found.is_empty() {
        CheckResult::warn(0.2, "No recognized package manifest found")
            .with_suggestion("Add a package manifest appropriate for your language (e.g. Cargo.toml, package.json, pyproject.toml)")
    } else {
        CheckResult::pass(format!("Manifest found: {}", found.join(", ")))
    }
}

fn check_build_tool(ctx: &RepoContext) -> CheckResult {
    let tools = [
        ("Makefile",      "Make"),
        ("makefile",      "Make"),
        ("GNUmakefile",   "GNU Make"),
        ("Justfile",      "Just"),
        ("justfile",      "Just"),
        ("Taskfile.yml",  "Task"),
        ("Taskfile.yaml", "Task"),
        ("taskfile.yml",  "Task"),
        ("Rakefile",      "Rake"),
        ("Brakeman",      "Brakeman"),
        ("Gruntfile.js",  "Grunt"),
        ("Gulpfile.js",   "Gulp"),
        ("gulpfile.js",   "Gulp"),
        ("build.sh",       "shell build script"),
    ];

    let mut seen = std::collections::HashSet::new();
    let found: Vec<&str> = tools.iter()
        .filter(|(name, _)| ctx.has_file(name))
        .map(|(_, label)| *label)
        .filter(|label| seen.insert(*label))
        .collect();

    if found.is_empty() {
        CheckResult::warn(0.0, "No build orchestration tool found (Makefile, Justfile, etc.)")
            .with_suggestion("Add a Makefile or Justfile with common tasks: build, test, lint, fmt, clean")
    } else {
        CheckResult::pass(format!("Build tool found: {}", found.join(", ")))
    }
}

fn check_dev_setup(ctx: &RepoContext) -> CheckResult {
    let has_devcontainer = ctx.has_directory(".devcontainer");
    let has_nix = ctx.has_file("flake.nix") || ctx.has_file("shell.nix") || ctx.has_file("default.nix");
    let has_docker_compose = ctx.has_file("docker-compose.yml") || ctx.has_file("docker-compose.yaml");
    let has_vagrant = ctx.has_file("Vagrantfile");
    let has_setup_script = ctx.file_path_contains("script/setup")
        || ctx.file_path_contains("script/bootstrap")
        || ctx.file_path_contains("scripts/setup.sh")
        || ctx.file_path_contains("scripts/bootstrap.sh");

    let mut found = vec![];
    if has_devcontainer { found.push(".devcontainer"); }
    if has_nix          { found.push("Nix flake/shell"); }
    if has_docker_compose { found.push("docker-compose"); }
    if has_vagrant      { found.push("Vagrantfile"); }
    if has_setup_script { found.push("setup script"); }

    if found.is_empty() {
        CheckResult::warn(0.0, "No reproducible dev environment setup found")
            .with_suggestion("Add a .devcontainer, docker-compose.yml, or script/bootstrap to make onboarding easy")
    } else {
        CheckResult::pass(format!("Dev environment setup: {}", found.join(", ")))
    }
}
