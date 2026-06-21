use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
pub enum Language {
    Rust,
    Python,
    JavaScript,
    TypeScript,
    Go,
    Java,
    Kotlin,
    Scala,
    CSharp,
    Cpp,
    C,
    Ruby,
    PHP,
    Swift,
    Dart,
    Elixir,
    Haskell,
    Lua,
    Shell,
    Other(String),
}

impl Language {
    pub fn name(&self) -> String {
        match self {
            Language::Rust => "Rust".into(),
            Language::Python => "Python".into(),
            Language::JavaScript => "JavaScript".into(),
            Language::TypeScript => "TypeScript".into(),
            Language::Go => "Go".into(),
            Language::Java => "Java".into(),
            Language::Kotlin => "Kotlin".into(),
            Language::Scala => "Scala".into(),
            Language::CSharp => "C#".into(),
            Language::Cpp => "C++".into(),
            Language::C => "C".into(),
            Language::Ruby => "Ruby".into(),
            Language::PHP => "PHP".into(),
            Language::Swift => "Swift".into(),
            Language::Dart => "Dart".into(),
            Language::Elixir => "Elixir".into(),
            Language::Haskell => "Haskell".into(),
            Language::Lua => "Lua".into(),
            Language::Shell => "Shell".into(),
            Language::Other(s) => s.clone(),
        }
    }
}

pub fn detect(files: &[PathBuf]) -> Vec<Language> {
    let mut counts: HashMap<Language, usize> = HashMap::new();

    for file in files {
        // Manifest files get a large boost — they're definitive indicators
        let boost = manifest_language(file);
        if let Some(lang) = boost {
            *counts.entry(lang).or_insert(0) += 20;
            continue;
        }

        // Extension-based detection
        if let Some(lang) = ext_language(file) {
            *counts.entry(lang).or_insert(0) += 1;
        }
    }

    let mut ranked: Vec<(Language, usize)> = counts.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1));
    ranked.into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(lang, _)| lang)
        .collect()
}

fn manifest_language(file: &PathBuf) -> Option<Language> {
    let name = file.file_name()?.to_str()?.to_lowercase();
    match name.as_str() {
        "cargo.toml"               => Some(Language::Rust),
        "go.mod"                   => Some(Language::Go),
        "pom.xml"                  => Some(Language::Java),
        "build.gradle"             => Some(Language::Java),
        "build.gradle.kts"         => Some(Language::Kotlin),
        "gemfile"                  => Some(Language::Ruby),
        "composer.json"            => Some(Language::PHP),
        "pubspec.yaml"             => Some(Language::Dart),
        "mix.exs"                  => Some(Language::Elixir),
        "stack.yaml"               => Some(Language::Haskell),
        "cabal.project"            => Some(Language::Haskell),
        "package.swift"            => Some(Language::Swift),
        _ if name.starts_with("cmakelists") => Some(Language::Cpp),
        _ => None,
    }
}

fn ext_language(file: &PathBuf) -> Option<Language> {
    let ext = file.extension()?.to_str()?.to_lowercase();
    match ext.as_str() {
        "rs"                       => Some(Language::Rust),
        "py" | "pyw" | "pyi"      => Some(Language::Python),
        "js" | "mjs" | "cjs"      => Some(Language::JavaScript),
        "ts" | "tsx" | "mts"      => Some(Language::TypeScript),
        "jsx"                      => Some(Language::JavaScript),
        "go"                       => Some(Language::Go),
        "java"                     => Some(Language::Java),
        "kt" | "kts"               => Some(Language::Kotlin),
        "scala" | "sc"             => Some(Language::Scala),
        "cs"                       => Some(Language::CSharp),
        "cpp" | "cc" | "cxx" | "hh" | "hpp" => Some(Language::Cpp),
        "c" | "h"                  => Some(Language::C),
        "rb"                       => Some(Language::Ruby),
        "php" | "phtml"            => Some(Language::PHP),
        "swift"                    => Some(Language::Swift),
        "dart"                     => Some(Language::Dart),
        "ex" | "exs"               => Some(Language::Elixir),
        "hs" | "lhs"               => Some(Language::Haskell),
        "lua"                      => Some(Language::Lua),
        "sh" | "bash" | "zsh" | "fish" => Some(Language::Shell),
        _                          => None,
    }
}
