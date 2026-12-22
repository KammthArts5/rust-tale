//! Vérification automatique de la cohérence du guide (`GUIDE.md` + `guide/`).
//!
//! CONCEPT: un test d'intégration n'est pas obligé de tester le code du
//! crate : ici, il lit des fichiers Markdown avec la bibliothèque standard
//! et n'importe aucune dépendance.
//! WHY: le guide est découpé en plus de trente fichiers ; une édition peut
//! casser un lien relatif, une ancre `sec-x.y` ou un renvoi « §X.Y » sans
//! que `cargo check` ne s'en aperçoive. Ce test transforme ces régressions
//! en échec de `cargo test`.
//! WARNING: le test garantit le socle mécanique (liens, ancres, renvois
//! liés), pas la justesse du contenu — qui reste une affaire de relecture.
//! RUST BOOK: ch. 11 (Testing) et ch. 8 (Collections, pour `BTreeMap`).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Racine du dépôt : tout ce que le test lit vit sous `CARGO_MANIFEST_DIR`.
fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Collecte récursivement les fichiers `.md` de `dir` (ordre trié, donc
/// messages d'erreur déterministes d'une exécution à l'autre).
fn collect_markdown(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .expect("dossier du guide lisible")
        .map(|entry| entry.expect("entrée lisible").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_markdown(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            out.push(path);
        }
    }
}

/// Chemin relatif, séparé par des `/`, d'un fichier sous la racine.
fn relative_posix(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .expect("fichier sous la racine du dépôt")
        .components()
        .map(|component| component.as_os_str().to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join("/")
}

/// Résout `.` et `..` sans dépendre du système de fichiers.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Extrait les URLs des liens Markdown `[texte](url)` d'une ligne.
fn extract_link_urls(line: &str) -> Vec<String> {
    let mut urls = Vec::new();
    let mut rest = line;
    while let Some(open) = rest.find("](") {
        let after = &rest[open + 2..];
        match after.find(')') {
            Some(close) => {
                urls.push(after[..close].to_string());
                rest = &after[close + 1..];
            }
            None => break,
        }
    }
    urls
}

/// Supprime les spans `[texte](url)` d'une ligne (le texte inclus).
fn strip_links(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    loop {
        let Some(open) = rest.find('[') else {
            out.push_str(rest);
            break;
        };
        let Some(relative) = rest[open..].find("](") else {
            out.push_str(rest);
            break;
        };
        let after = &rest[open + relative + 2..];
        let Some(close) = after.find(')') else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..open]);
        rest = &after[close + 1..];
    }
    out
}

/// Supprime le contenu des spans `` `code` `` inline d'une ligne.
fn strip_inline_code(line: &str) -> String {
    line.split('`')
        .enumerate()
        .filter(|(index, _)| index % 2 == 0)
        .map(|(_, part)| part)
        .collect()
}

/// Trouve les renvois « §X.Y » (deux composants) hors liens et hors code.
fn find_unlinked_section_refs(plain: &str) -> Vec<String> {
    let mut refs = Vec::new();
    for (idx, _) in plain.match_indices('§') {
        let after = &plain[idx + '§'.len_utf8()..];
        let integer = after
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(after.len());
        if integer == 0 {
            continue;
        }
        let Some(fraction) = after[integer..].strip_prefix('.') else {
            continue;
        };
        let fraction_end = fraction
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(fraction.len());
        if fraction_end > 0 {
            refs.push(format!("§{}", &after[..integer + 1 + fraction_end]));
        }
    }
    refs
}

#[test]
fn guide_links_anchors_and_section_refs_are_valid() {
    let root = repo_root();
    let mut paths = vec![root.join("GUIDE.md")];
    collect_markdown(&root.join("guide"), &mut paths);
    paths.sort();

    let mut files: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in &paths {
        let relative = relative_posix(path, &root);
        let content = fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("lecture impossible de {relative} : {error}"));
        files.insert(relative, content.lines().map(str::to_string).collect());
    }

    let mut errors: Vec<String> = Vec::new();

    for (relative, lines) in &files {
        let base_dir = root
            .join(relative)
            .parent()
            .expect("parent du fichier")
            .to_path_buf();
        let mut in_fence = false;
        for (index, line) in lines.iter().enumerate() {
            if line.trim_start().starts_with("```") {
                in_fence = !in_fence;
                continue;
            }
            if in_fence {
                continue;
            }
            let lineno = index + 1;

            for url in extract_link_urls(line) {
                let (path_part, fragment) = match url.split_once('#') {
                    Some((path, fragment)) => (path.to_string(), Some(fragment.to_string())),
                    None => (url.clone(), None),
                };
                if path_part.ends_with('/') {
                    let dir = normalize(&base_dir.join(&path_part));
                    if !dir.is_dir() {
                        errors.push(format!(
                            "{relative}:{lineno} : dossier introuvable « {url} »"
                        ));
                    }
                    continue;
                }
                // Lien interne (`#ancre` sans chemin) : la cible est le
                // fichier courant, pas son dossier.
                let target = if path_part.is_empty() {
                    root.join(relative)
                } else {
                    normalize(&base_dir.join(&path_part))
                };
                if !target.exists() {
                    errors.push(format!("{relative}:{lineno} : lien cassé « {url} »"));
                    continue;
                }
                if let Some(fragment) = &fragment {
                    if target.extension().is_some_and(|ext| ext == "md") {
                        let target_relative = relative_posix(&target, &root);
                        let anchor = format!(r#"<a id="{fragment}"></a>"#);
                        let found = files.get(&target_relative).is_some_and(|target_lines| {
                            target_lines.iter().any(|l| l.contains(&anchor))
                        });
                        if !found {
                            errors.push(format!(
                                "{relative}:{lineno} : ancre manquante « {fragment} » dans {target_relative}"
                            ));
                        }
                    } else {
                        errors.push(format!(
                            "{relative}:{lineno} : ancre « {fragment} » sur un fichier non Markdown « {url} »"
                        ));
                    }
                }
            }

            let plain = strip_inline_code(&strip_links(line));
            for reference in find_unlinked_section_refs(&plain) {
                errors.push(format!(
                    "{relative}:{lineno} : renvoi « {reference} » non transformé en lien"
                ));
            }
        }
    }

    assert!(
        errors.is_empty(),
        "cohérence du guide rompue ({} problème(s)) :\n{}",
        errors.len(),
        errors.join("\n"),
    );
}
