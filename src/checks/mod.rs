pub mod readme;
pub mod license;
pub mod tests;
pub mod build;
pub mod ci;
pub mod structure;
pub mod security;
pub mod docs;

use std::path::{Path, PathBuf};
use crate::detector::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub enum Category {
    Readme,
    License,
    Testing,
    Build,
    Ci,
    Security,
    Documentation,
    Structure,
}

impl Category {
    pub fn label(&self) -> &'static str {
        match self {
            Category::Readme => "README",
            Category::License => "License",
            Category::Testing => "Testing",
            Category::Build => "Build System",
            Category::Ci => "CI/CD",
            Category::Security => "Security",
            Category::Documentation => "Documentation",
            Category::Structure => "Structure",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Status {
    Pass,
    Warn,
    Fail,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct CheckResult {
    pub status: Status,
    /// 0.0 – 1.0
    pub score: f32,
    pub message: String,
    pub details: Vec<String>,
    pub suggestions: Vec<String>,
}

impl CheckResult {
    pub fn pass(message: impl Into<String>) -> Self {
        Self { status: Status::Pass, score: 1.0, message: message.into(), details: vec![], suggestions: vec![] }
    }

    pub fn warn(score: f32, message: impl Into<String>) -> Self {
        Self { status: Status::Warn, score: score.clamp(0.0, 1.0), message: message.into(), details: vec![], suggestions: vec![] }
    }

    pub fn fail(message: impl Into<String>) -> Self {
        Self { status: Status::Fail, score: 0.0, message: message.into(), details: vec![], suggestions: vec![] }
    }

    pub fn with_detail(mut self, d: impl Into<String>) -> Self {
        self.details.push(d.into()); self
    }

    pub fn with_suggestion(mut self, s: impl Into<String>) -> Self {
        self.suggestions.push(s.into()); self
    }
}

pub struct Check {
    pub name: &'static str,
    pub category: Category,
    pub weight: f32,
    pub run: fn(&RepoContext) -> CheckResult,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct CheckOutcome {
    pub name: String,
    pub category: Category,
    pub weight: f32,
    pub result: CheckResult,
}

pub struct RepoContext {
    pub root: PathBuf,
    pub files: Vec<PathBuf>,
    pub languages: Vec<Language>,
}

impl RepoContext {
    /// Case-insensitive exact filename match, preferring root-level files.
    pub fn has_file(&self, name: &str) -> bool {
        self.find_file(name).is_some()
    }

    pub fn find_file(&self, name: &str) -> Option<&PathBuf> {
        let lower = name.to_lowercase();
        let name_matches = |f: &&PathBuf| {
            f.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.to_lowercase() == lower)
                .unwrap_or(false)
        };
        // Prefer root-level (single component) first
        self.files.iter().find(|f| f.components().count() == 1 && name_matches(f))
            .or_else(|| self.files.iter().find(name_matches))
    }

    /// Case-insensitive match for any of the given names, preferring root-level files.
    pub fn find_any_file<'a>(&self, names: &'a [&'a str]) -> Option<&PathBuf> {
        let lowers: Vec<String> = names.iter().map(|n| n.to_lowercase()).collect();
        let name_matches = |f: &&PathBuf| {
            f.file_name()
                .and_then(|n| n.to_str())
                .map(|n| lowers.contains(&n.to_lowercase()))
                .unwrap_or(false)
        };
        self.files.iter().find(|f| f.components().count() == 1 && name_matches(f))
            .or_else(|| self.files.iter().find(name_matches))
    }

    /// True if any file lives under a subdirectory named `dir` (case-insensitive).
    pub fn has_directory(&self, dir: &str) -> bool {
        let dir_lower = dir.to_lowercase();
        self.files.iter().any(|f| {
            f.components().any(|c| {
                matches!(c, std::path::Component::Normal(n)
                    if n.to_str().map(|s| s.to_lowercase() == dir_lower).unwrap_or(false))
            })
        })
    }

    pub fn read_file(&self, rel: &Path) -> Option<String> {
        std::fs::read_to_string(self.root.join(rel)).ok()
    }

    pub fn count_files_by_ext(&self, ext: &str) -> usize {
        let ext_l = ext.to_lowercase();
        self.files.iter().filter(|f| {
            f.extension().and_then(|e| e.to_str())
                .map(|e| e.to_lowercase() == ext_l).unwrap_or(false)
        }).count()
    }

    pub fn files_in_dir<'a>(&'a self, dir: &str) -> impl Iterator<Item = &'a PathBuf> {
        let dir_lower = dir.to_lowercase();
        self.files.iter().filter(move |f| {
            f.components().next().and_then(|c| {
                if let std::path::Component::Normal(n) = c {
                    n.to_str().map(|s| s.to_lowercase() == dir_lower)
                } else {
                    None
                }
            }).unwrap_or(false)
        })
    }

    /// Convert a relative path to a forward-slash string (cross-platform).
    pub fn path_str(p: &Path) -> String {
        p.to_string_lossy().replace('\\', "/")
    }

    pub fn file_path_contains(&self, segment: &str) -> bool {
        let seg_lower = segment.to_lowercase();
        self.files.iter().any(|f| {
            RepoContext::path_str(f).to_lowercase().contains(&seg_lower)
        })
    }
}
