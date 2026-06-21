use super::{Category, Check, CheckResult, RepoContext};

pub fn checks() -> Vec<Check> {
    vec![
        Check { name: "License exists",     category: Category::License, weight: 2.0, run: check_exists },
        Check { name: "License recognized", category: Category::License, weight: 0.5, run: check_recognized },
    ]
}

const CANDIDATES: &[&str] = &[
    "LICENSE", "LICENSE.md", "LICENSE.txt", "LICENSE.rst",
    "LICENCE", "LICENCE.md", "LICENCE.txt",
    "COPYING", "COPYING.md", "COPYING.txt",
];

fn check_exists(ctx: &RepoContext) -> CheckResult {
    match ctx.find_any_file(CANDIDATES) {
        Some(p) => CheckResult::pass(format!("{} found", p.display())),
        None => CheckResult::fail("No license file found")
            .with_suggestion("Add a LICENSE file. choosealicense.com can help you pick one"),
    }
}

fn check_recognized(ctx: &RepoContext) -> CheckResult {
    let path = match ctx.find_any_file(CANDIDATES) {
        Some(p) => p.clone(),
        None => return CheckResult::fail("No license file to check"),
    };
    let content = match ctx.read_file(&path) {
        Some(c) => c,
        None => return CheckResult::fail("Could not read license file"),
    };
    let lower = content.to_lowercase();

    let license_type = if lower.contains("mit license") || lower.contains("permission is hereby granted, free of charge") {
        Some("MIT")
    } else if lower.contains("apache license") && lower.contains("version 2") {
        Some("Apache 2.0")
    } else if lower.contains("gnu general public license") && lower.contains("version 3") {
        Some("GPL-3.0")
    } else if lower.contains("gnu general public license") && lower.contains("version 2") {
        Some("GPL-2.0")
    } else if lower.contains("gnu lesser general public license") {
        Some("LGPL")
    } else if lower.contains("mozilla public license") {
        Some("MPL-2.0")
    } else if lower.contains("bsd 2-clause") || lower.contains("simplified bsd") {
        Some("BSD-2-Clause")
    } else if lower.contains("bsd 3-clause") || lower.contains("new bsd") {
        Some("BSD-3-Clause")
    } else if lower.contains("isc license") || lower.contains("isc permission") {
        Some("ISC")
    } else if lower.contains("unlicense") || lower.contains("this is free and unencumbered") {
        Some("Unlicense")
    } else if lower.contains("creative commons") {
        Some("Creative Commons")
    } else {
        None
    };

    match license_type {
        Some(t) => CheckResult::pass(format!("Identified as {t}"))
            .with_detail(format!("License type: {t}")),
        None => CheckResult::warn(0.5, "License file present but type not recognized")
            .with_suggestion("Use a standard SPDX license identifier to make the license machine-readable"),
    }
}
