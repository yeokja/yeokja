use crate::model::SegmentId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

const CURRENT_VERSION: u32 = 1;

fn sorted<S: serde::Serializer>(map: &HashMap<String, String>, serializer: S) -> Result<S::Ok, S::Error> {
    map.iter().collect::<std::collections::BTreeMap<_, _>>().serialize(serializer)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateFile {
    pub version: u32,
    pub source_hash: u64,
    pub segments: Vec<SegmentState>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SegmentState {
    pub id: SegmentId,
    pub source: String,
    pub source_hash: u64,
    pub context_hash: u64,
    pub translation: Option<String>,
    /// Written in key order: a `HashMap` iterates in a different order in
    /// every process, so each save would otherwise reorder every snapshot
    /// and bury real changes in the diff.
    #[serde(default, serialize_with = "sorted")]
    pub glossary_snapshot: HashMap<String, String>,
    pub translated_at: Option<DateTime<Utc>>,
    /// What wrote `translation`. Absent on a segment translated before this
    /// was recorded; the file is written back without the field, as it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translated_by: Option<Translator>,
    #[serde(default)]
    pub issues: Vec<String>,
}

/// What wrote a segment's translation: the provider and model of the project's
/// `[provider]` at the time, or an origin that involved no model.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Translator {
    /// A `[provider] type`, or [`Translator::SOURCE`] or [`Translator::MANUAL`].
    pub provider: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

impl Translator {
    /// The segment held nothing to translate and keeps its source text.
    pub const SOURCE: &'static str = "source";
    /// A person wrote the translation through the review server.
    pub const MANUAL: &'static str = "manual";

    pub fn model(provider: &str, model: &str) -> Self {
        Self { provider: provider.to_string(), model: (!model.is_empty()).then(|| model.to_string()) }
    }

    pub fn source() -> Self {
        Self { provider: Self::SOURCE.to_string(), model: None }
    }

    pub fn manual() -> Self {
        Self { provider: Self::MANUAL.to_string(), model: None }
    }
}

impl std::fmt::Display for Translator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.model {
            Some(model) => write!(f, "{} / {}", self.provider, model),
            None => write!(f, "{}", self.provider),
        }
    }
}

/// How many translations a [`Translator`] wrote, and when.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TranslatorTally {
    pub segments: usize,
    pub first: Option<DateTime<Utc>>,
    pub last: Option<DateTime<Utc>>,
}

/// The stored translations among `segments`, counted by what wrote them.
/// `None` collects the translations that record nothing: those written before
/// `translated_by` existed.
pub fn tally_translators<'a>(
    segments: impl IntoIterator<Item = &'a SegmentState>,
) -> std::collections::BTreeMap<Option<Translator>, TranslatorTally> {
    let mut tallies: std::collections::BTreeMap<Option<Translator>, TranslatorTally> = Default::default();
    for segment in segments.into_iter().filter(|segment| segment.translation.is_some()) {
        let tally = tallies.entry(segment.translated_by.clone()).or_default();
        tally.segments += 1;
        if let Some(at) = segment.translated_at {
            tally.first = Some(tally.first.map_or(at, |first| first.min(at)));
            tally.last = Some(tally.last.map_or(at, |last| last.max(at)));
        }
    }
    tallies
}

#[derive(Debug, thiserror::Error)]
pub enum StateError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

impl StateFile {
    pub fn new(source_hash: u64) -> Self {
        Self {
            version: CURRENT_VERSION,
            source_hash,
            segments: Vec::new(),
        }
    }

    pub fn load(path: &Path) -> Result<Self, StateError> {
        let content = std::fs::read_to_string(path)?;
        let state: Self = serde_json::from_str(&content)?;
        Ok(state)
    }

    pub fn save(&self, path: &Path) -> Result<(), StateError> {
        let json = serde_json::to_string_pretty(self)?;
        // A configured state_dir is not required to exist up front.
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let tmp_path = path.with_extension("json.tmp");
        std::fs::write(&tmp_path, &json)?;
        std::fs::rename(&tmp_path, path)?;
        Ok(())
    }

    /// Where the state for `source_path` lives. Without a `state_dir` it is a
    /// sidecar next to the source; with one, the source's project-relative
    /// path is mirrored under that directory, so a read-only source tree
    /// (e.g. a git submodule) is never written into.
    ///
    /// Project-relative means relative to the working directory, which is the
    /// project root everywhere a config is loaded. An absolute `source_path`
    /// outside the project keeps the sidecar layout.
    pub fn state_file_path(source_path: &Path, state_dir: Option<&Path>) -> std::path::PathBuf {
        let file_name = source_path.file_name().expect("source path must have a file name").to_string_lossy();
        let sidecar = source_path.with_file_name(format!("{file_name}.yeokja.json"));
        let Some(dir) = state_dir else {
            return sidecar;
        };
        let rel = source_path.strip_prefix(".").unwrap_or(source_path);
        let rel = if rel.is_absolute() {
            let under_cwd = std::env::current_dir()
                .ok()
                .and_then(|cwd| rel.strip_prefix(cwd).ok().map(Path::to_path_buf));
            match under_cwd {
                Some(p) => p,
                None => return sidecar,
            }
        } else {
            rel.to_path_buf()
        };
        dir.join(rel.with_file_name(format!("{file_name}.yeokja.json")))
    }

    pub fn find_by_hash(&self, source_hash: u64) -> Vec<&SegmentState> {
        self.segments.iter().filter(|s| s.source_hash == source_hash).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn state_file_path_generation() {
        let path = Path::new("/book/chapter1.md");
        let state_path = StateFile::state_file_path(path, None);
        assert_eq!(state_path, Path::new("/book/chapter1.md.yeokja.json"));
    }

    #[test]
    fn state_dir_mirrors_the_project_relative_source_path() {
        let path = Path::new("./upstream/chapters/ch1.adoc");
        let state_path = StateFile::state_file_path(path, Some(Path::new("state")));
        assert_eq!(
            state_path,
            Path::new("state/upstream/chapters/ch1.adoc.yeokja.json")
        );
    }

    #[test]
    fn absolute_source_under_the_project_still_lands_in_state_dir() {
        let path = std::env::current_dir().unwrap().join("book/ch1.md");
        let state_path = StateFile::state_file_path(&path, Some(Path::new("state")));
        assert_eq!(state_path, Path::new("state/book/ch1.md.yeokja.json"));
    }

    #[test]
    fn absolute_source_outside_the_project_keeps_its_sidecar() {
        let path = Path::new("/elsewhere/ch1.md");
        let state_path = StateFile::state_file_path(path, Some(Path::new("state")));
        assert_eq!(state_path, Path::new("/elsewhere/ch1.md.yeokja.json"));
    }

    #[test]
    fn save_creates_the_state_dir_on_demand() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("state/upstream/ch1.md.yeokja.json");
        StateFile::new(1).save(&path).unwrap();
        assert!(path.exists());
    }

    #[test]
    fn save_and_load_roundtrip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.md.yeokja.json");
        let mut state = StateFile::new(12345);
        state.segments.push(SegmentState {
            id: SegmentId::new(0, 0, 0),
            source: "Hello.".to_string(),
            source_hash: 111,
            context_hash: 222,
            translation: Some("안녕하세요.".to_string()),
            glossary_snapshot: HashMap::new(),
            translated_at: Some(Utc::now()),
            translated_by: None,
            issues: Vec::new(),
        });
        state.save(&path).unwrap();
        let loaded = StateFile::load(&path).unwrap();
        assert_eq!(loaded.version, 1);
        assert_eq!(loaded.source_hash, 12345);
        assert_eq!(loaded.segments.len(), 1);
        assert_eq!(loaded.segments[0].source, "Hello.");
        assert_eq!(loaded.segments[0].translation.as_deref(), Some("안녕하세요."));
    }

    /// A state file written before `translated_by` existed loads, and is
    /// written back byte for byte.
    #[test]
    fn a_state_file_without_translators_is_written_back_unchanged() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("old.md.yeokja.json");
        let old = r#"{
  "version": 1,
  "source_hash": 7,
  "segments": [
    {
      "id": "section:0/block:0/seg:0",
      "source": "Hello.",
      "source_hash": 111,
      "context_hash": 222,
      "translation": "안녕하세요.",
      "glossary_snapshot": {},
      "translated_at": "2026-01-02T03:04:05.123456Z",
      "issues": []
    }
  ]
}"#;
        std::fs::write(&path, old).unwrap();
        let state = StateFile::load(&path).unwrap();
        assert_eq!(state.segments[0].translated_by, None);
        state.save(&path).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), old);
    }

    #[test]
    fn the_translator_is_stored_after_the_time_and_read_back() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("new.md.yeokja.json");
        let mut state = StateFile::new(0);
        let mut segment = state_with_snapshot();
        segment.translation = Some("가".to_string());
        segment.translated_by = Some(Translator::model("claude_code", "claude-opus-5-5"));
        state.segments.push(segment.clone());
        segment.translated_by = Some(Translator::source());
        state.segments.push(segment);
        state.save(&path).unwrap();
        let json = std::fs::read_to_string(&path).unwrap();
        assert!(
            json.contains("\"translated_at\": null,\n      \"translated_by\": {\n        \"provider\": \"claude_code\",\n        \"model\": \"claude-opus-5-5\"\n      },\n      \"issues\""),
            "{json}"
        );
        assert!(json.contains("\"translated_by\": {\n        \"provider\": \"source\"\n      }"), "{json}");
        let loaded = StateFile::load(&path).unwrap();
        assert_eq!(loaded.segments, state.segments);
    }

    #[test]
    fn translators_are_tallied_with_unrecorded_translations_apart() {
        let at = |day: u32| Some(format!("2026-01-{day:02}T00:00:00Z").parse::<DateTime<Utc>>().unwrap());
        let segment = |translation: Option<&str>, by: Option<Translator>, day: u32| SegmentState {
            translation: translation.map(str::to_string),
            translated_by: by,
            translated_at: at(day),
            ..state_with_snapshot()
        };
        let opus = Translator::model("claude_code", "claude-opus-5-5");
        let tallies = tally_translators(&[
            segment(Some("가"), None, 3),
            segment(Some("나"), None, 1),
            segment(Some("다"), Some(opus.clone()), 9),
            segment(None, None, 5),
        ]);
        assert_eq!(tallies.len(), 2);
        assert_eq!(tallies[&None], TranslatorTally { segments: 2, first: at(1), last: at(3) });
        assert_eq!(tallies[&Some(opus.clone())], TranslatorTally { segments: 1, first: at(9), last: at(9) });
        assert_eq!(opus.to_string(), "claude_code / claude-opus-5-5");
        assert_eq!(Translator::model("codex", "").to_string(), "codex");
    }

    #[test]
    fn atomic_write_leaves_no_tmp_on_success() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.md.yeokja.json");
        let tmp_path = path.with_extension("json.tmp");
        let state = StateFile::new(1);
        state.save(&path).unwrap();
        assert!(path.exists());
        assert!(!tmp_path.exists());
    }

    #[test]
    fn glossary_snapshot_is_written_in_key_order() {
        let mut state = StateFile::new(0);
        let mut segment = state_with_snapshot();
        segment.glossary_snapshot = [("zeta", "제타"), ("alpha", "알파"), ("mu", "뮤")]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        state.segments.push(segment);
        let json = serde_json::to_string_pretty(&state).unwrap();
        let (a, m, z) = (json.find("alpha").unwrap(), json.find("\"mu\"").unwrap(), json.find("zeta").unwrap());
        assert!(a < m && m < z);
    }

    fn state_with_snapshot() -> SegmentState {
        SegmentState {
            id: SegmentId::new(0, 0, 0),
            source: "a".to_string(),
            source_hash: 1,
            context_hash: 2,
            translation: None,
            glossary_snapshot: HashMap::new(),
            translated_at: None,
            translated_by: None,
            issues: vec![],
        }
    }
}
