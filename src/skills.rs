//! Skills built into the binary, served by the `io.modelcontextprotocol/skills` extension
//! (SEP-2640).
//!
//! rmcp's `SkillCatalog` only loads from a folder on disk; these files come from
//! `include_bytes!` (under `src/skills/`, which the Docker build copies) and the manifest uses
//! rmcp's types: [`SkillResource::from_bytes`] takes the sha256 digest and size of the exact
//! bytes `resources/read` serves. No `resources/directory/read` (`directoryRead` stays false):
//! the manifest already lists every file.

use std::collections::BTreeMap;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use rmcp::ErrorData;
use rmcp::model::{
    GetSkillResult, ListSkillsResult, ReadResourceResult, Resource, ResourceContents, SKILL_MD, Skill, SkillFrontmatter, SkillResource,
    SkillResources,
};

/// A skill as the binary carries it: its path (the last segment is the frontmatter `name`) and
/// its files, `SKILL.md` among them.
#[derive(Debug, Clone, Copy)]
pub struct Embedded {
    /// The skill's path in the URI `skill://<path>/SKILL.md`.
    pub path: &'static str,
    /// `(relative path, bytes)` of each file.
    pub files: &'static [(&'static str, &'static [u8])],
}

struct File {
    bytes: &'static [u8],
    mime: &'static str,
}

/// The catalog that answers `skills/list`, `skills/get`, `resources/list` and `resources/read`.
/// The cache hints are the caller's.
pub struct Skills {
    skills: Vec<Skill>,
    files: BTreeMap<String, File>,
}

impl Skills {
    /// Builds each skill's manifest and checks the spec's rules (name equal to the last path
    /// segment, `SKILL.md` present, well-formed digests).
    pub fn new(embedded: &[Embedded]) -> Result<Self, String> {
        let mut skills = Vec::new();
        let mut files = BTreeMap::new();
        for e in embedded {
            let skill_md =
                e.files.iter().find(|(name, _)| *name == SKILL_MD).ok_or_else(|| format!("skill {} has no {SKILL_MD}", e.path))?;
            let frontmatter = frontmatter(skill_md.1).map_err(|err| format!("{}/{SKILL_MD}: {err}", e.path))?;
            let mut manifest = Vec::new();
            for (name, bytes) in e.files {
                let uri = format!("skill://{}/{name}", e.path);
                manifest.push(SkillResource::from_bytes(&uri, bytes));
                if files.insert(uri.clone(), File { bytes, mime: mime(name) }).is_some() {
                    return Err(format!("{uri} appears twice"));
                }
            }
            let skill = Skill::new(format!("skill://{}/{SKILL_MD}", e.path), frontmatter, SkillResources::Files(manifest));
            skill.validate().map_err(|err| err.to_string())?;
            skills.push(skill);
        }
        skills.sort_by(|a, b| a.uri.cmp(&b.uri));
        Ok(Skills { skills, files })
    }

    /// `skills/list`: all of them on one page.
    pub fn list(&self) -> ListSkillsResult {
        ListSkillsResult::with_all_items(self.skills.clone())
    }

    /// `skills/get`; -32602 for a URI that is not a skill served here.
    pub fn get(&self, uri: &str) -> Result<GetSkillResult, ErrorData> {
        self.skills
            .iter()
            .find(|s| s.uri == uri)
            .map(|s| GetSkillResult::new(s.clone()))
            .ok_or_else(|| ErrorData::invalid_params(format!("unknown skill: {uri}"), None))
    }

    /// Each skill's `SKILL.md`, for `resources/list`.
    pub fn resources(&self) -> Vec<Resource> {
        self.skills
            .iter()
            .map(|s| {
                let size = self.files.get(&s.uri).map_or(0, |f| f.bytes.len() as u64);
                Resource::new(&s.uri, s.name()).with_description(&s.frontmatter.description).with_mime_type("text/markdown").with_size(size)
            })
            .collect()
    }

    /// `resources/read` of a skill file, or `None` if the URI is not one.
    pub fn read(&self, uri: &str) -> Option<ReadResourceResult> {
        let f = self.files.get(uri)?;
        // Text only when it is UTF-8 without NUL; anything else in base64, the same bytes as the digest.
        let contents = match std::str::from_utf8(f.bytes) {
            Ok(text) if f.mime.starts_with("text/") && !text.contains('\0') => ResourceContents::text(text, uri),
            _ => ResourceContents::blob(BASE64_STANDARD.encode(f.bytes), uri),
        };
        Some(ReadResourceResult::new(vec![contents.with_mime_type(f.mime)]))
    }
}

/// Markdown is text; anything else goes as base64.
fn mime(name: &str) -> &'static str {
    if name.ends_with(".md") { "text/markdown" } else { "application/octet-stream" }
}

/// Reads `name`, `description` and the other one-line fields of the `---` frontmatter.
///
/// shortcut: only `key: value` on one line (quotes optional); YAML lists and multi-line blocks
/// are out. Switch to the YAML parser when a skill needs them.
fn frontmatter(skill_md: &[u8]) -> Result<SkillFrontmatter, String> {
    let text = std::str::from_utf8(skill_md).map_err(|_| "not UTF-8")?;
    let body = text.strip_prefix("---\n").or_else(|| text.strip_prefix("---\r\n")).ok_or("no frontmatter (the first line must be ---)")?;
    let (block, _) = body.split_once("\n---").ok_or("frontmatter without its closing ---")?;
    let mut fields = BTreeMap::new();
    for line in block.lines().filter(|l| !l.trim().is_empty()) {
        let (key, value) = line.split_once(':').ok_or_else(|| format!("line not in key: value form: {line:?}"))?;
        let value = value.trim();
        let value = value.strip_prefix('"').and_then(|v| v.strip_suffix('"')).unwrap_or(value);
        fields.insert(key.trim().to_string(), value.to_string());
    }
    let name = fields.remove("name").ok_or("frontmatter without name")?;
    let description = fields.remove("description").ok_or("frontmatter without description")?;
    Ok(fields.into_iter().fold(SkillFrontmatter::new(name, description), |f, (k, v)| f.with_field(k, v)))
}

#[cfg(test)]
mod tests {
    use rmcp::model::sha256_digest;

    use super::*;

    const SKILL: &[u8] = b"---\nname: measure\ndescription: \"How to measure\"\nlicense: MIT\n---\n# Measure\n";
    const EXTRA: &[u8] = b"\x00\x01binary";

    #[test]
    fn the_manifest_has_the_digest_and_size_of_the_bytes_served() {
        let s = Skills::new(&[Embedded { path: "kit/measure", files: &[("SKILL.md", SKILL), ("ref/data.bin", EXTRA)] }]).unwrap();
        let list = s.list();
        let skill = &list.skills[0];
        assert_eq!((skill.uri.as_str(), skill.name()), ("skill://kit/measure/SKILL.md", "measure"));
        assert_eq!(skill.frontmatter.description, "How to measure");
        assert_eq!(skill.frontmatter.extra["license"], "MIT");
        let SkillResources::Files(files) = &skill.resources else { panic!() };
        assert_eq!(files.len(), 2);
        for f in files {
            let read = serde_json::to_value(s.read(&f.uri).unwrap()).unwrap();
            let c = &read["contents"][0];
            let bytes = match c["text"].as_str() {
                Some(t) => t.as_bytes().to_vec(),
                None => BASE64_STANDARD.decode(c["blob"].as_str().unwrap()).unwrap(),
            };
            f.verify(&bytes).unwrap();
            assert_eq!(f.digest, sha256_digest(&bytes));
        }
        assert!(s.get("skill://kit/other/SKILL.md").is_err());
        assert!(s.read("skill://kit/measure/nothing").is_none());
    }

    #[test]
    fn duplicate_paths_and_crlf() {
        let dup = Skills::new(&[
            Embedded { path: "measure", files: &[("SKILL.md", SKILL)] },
            Embedded { path: "measure", files: &[("SKILL.md", SKILL)] },
        ]);
        assert!(dup.err().is_some_and(|e| e.contains("twice")));
        const CRLF: &[u8] = b"---\r\nname: measure\r\ndescription: How to measure\r\n---\r\n# Measure\r\n";
        let s = Skills::new(&[Embedded { path: "measure", files: &[("SKILL.md", CRLF)] }]).unwrap();
        assert_eq!(s.list().skills[0].frontmatter.description, "How to measure");
    }

    #[test]
    fn the_name_must_match_the_path() {
        assert!(Skills::new(&[Embedded { path: "other", files: &[("SKILL.md", SKILL)] }]).is_err());
        assert!(Skills::new(&[Embedded { path: "measure", files: &[("x.md", SKILL)] }]).is_err());
    }
}
