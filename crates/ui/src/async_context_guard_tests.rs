//! Guard: after an `.await` inside `spawn_local`, the reactive owner is gone.
//! Context-dependent helpers (`t!`, `use_toast()`, ...) then warn and fall back
//! to German. Capture them in the component body before the `spawn_local`.

use std::fs;
use std::path::{Path, PathBuf};

const FORBIDDEN_AFTER_AWAIT: &[&str] = &[
    "t!(",
    "translate_with_params(",
    "translate_domain_error(",
    "use_toast(",
    "use_translations(",
    "use_locale(",
    "use_translator(",
    "use_app_state(",
    "use_selected_booth(",
    "use_error_logger(",
];

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read_dir") {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// Replaces comments, string and char literals with spaces (keeps offsets and newlines).
fn blank_non_code(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut out = bytes.to_vec();
    let mut i = 0;
    let blank = |out: &mut Vec<u8>, from: usize, to: usize| {
        for b in &mut out[from..to] {
            if *b != b'\n' {
                *b = b' ';
            }
        }
    };
    while i < bytes.len() {
        match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                let end = source[i..].find('\n').map_or(bytes.len(), |n| i + n);
                blank(&mut out, i, end);
                i = end;
            }
            b'"' => {
                let mut j = i + 1;
                while j < bytes.len() && bytes[j] != b'"' {
                    j += if bytes[j] == b'\\' { 2 } else { 1 };
                }
                let end = (j + 1).min(bytes.len());
                blank(&mut out, i + 1, end.saturating_sub(1).max(i + 1));
                i = end;
            }
            b'\'' => {
                // char literal ('x' or '\x'); lifetimes have no closing quote nearby
                let close = if bytes.get(i + 1) == Some(&b'\\') {
                    i + 3
                } else {
                    i + 2
                };
                if bytes.get(close) == Some(&b'\'') {
                    blank(&mut out, i + 1, close);
                    i = close + 1;
                } else {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    String::from_utf8(out).expect("utf8")
}

/// Returns the body (start offset, text) of every `spawn_local(...)` call.
fn spawn_local_bodies(code: &str) -> Vec<(usize, String)> {
    let mut bodies = Vec::new();
    let mut search_from = 0;
    while let Some(found) = code[search_from..].find("spawn_local(") {
        let start = search_from + found;
        search_from = start + "spawn_local(".len();
        let mut depth = 0usize;
        let mut end = None;
        for (offset, ch) in code[start..].char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(start + offset);
                        break;
                    }
                }
                _ => {}
            }
        }
        if let Some(end) = end {
            bodies.push((start, code[start..end].to_string()));
        }
    }
    bodies
}

fn violations_in(code: &str) -> Vec<(usize, &'static str)> {
    let mut violations = Vec::new();
    for (start, body) in spawn_local_bodies(code) {
        let Some(await_at) = body.find(".await") else {
            continue;
        };
        let after = &body[await_at..];
        for token in FORBIDDEN_AFTER_AWAIT {
            let mut from = 0;
            while let Some(pos) = after[from..].find(token) {
                let abs = from + pos;
                let preceded_by_ident = after[..abs]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_alphanumeric() || c == '_');
                if !preceded_by_ident {
                    let line = code[..start + await_at + abs].matches('\n').count() + 1;
                    violations.push((line, *token));
                }
                from = abs + token.len();
            }
        }
    }
    violations
}

#[test]
fn spawn_local_blocks_do_not_use_reactive_context_after_await() {
    let mut files = Vec::new();
    collect_rs_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );

    let mut report = Vec::new();
    for file in files {
        let source = fs::read_to_string(&file).expect("read source");
        for (line, token) in violations_in(&blank_non_code(&source)) {
            report.push(format!("{}:{line}: `{token}` after .await", file.display()));
        }
    }

    assert!(
        report.is_empty(),
        "Reactive-context helpers used after .await in spawn_local; capture them before the spawn \
         (e.g. `let tr = use_translator();`):\n{}",
        report.join("\n")
    );
}

#[test]
fn guard_flags_translation_after_await() {
    let code = blank_non_code("spawn_local(async move { save().await; let m = t!(\"a.b\")(); });");
    assert_eq!(violations_in(&code).len(), 1);
}

#[test]
fn guard_allows_translation_before_await_and_translator_handle() {
    let code = blank_non_code(
        "spawn_local(async move { let m = t!(\"a.b\")(); save().await; tr.get(\"x\"); });",
    );
    assert!(violations_in(&code).is_empty());
}
