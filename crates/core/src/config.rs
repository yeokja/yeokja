use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub project: ProjectSettings,
    #[serde(default)]
    pub sources: Vec<SourceConfig>,
    pub provider: ProviderConfig,
    #[serde(default)]
    pub server: Option<ServerConfig>,
    #[serde(default)]
    pub evaluation: Option<EvaluationConfig>,
    #[serde(default)]
    pub translation: Option<TranslationConfig>,
    /// Rules narrowing what gets translated. Everything is translated by
    /// default; each rule only ever removes content from that set.
    #[serde(default)]
    pub tables: Vec<TableRule>,
    #[serde(default)]
    pub derive: Option<DeriveConfig>,
    #[serde(default)]
    pub build: Option<BuildSection>,
}

/// How the buildable tree is derived: a base layer (typically an upstream
/// submodule) with overlays stacked on top, then patch/generate steps for
/// whatever a pure overlay cannot express. The tree is disposable — it is
/// assembled from scratch every time and atomically swapped into place.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeriveConfig {
    /// Layer 0, linked in verbatim (minus `.git`).
    pub base: String,
    /// Where the assembled tree lands.
    #[serde(default = "default_derive_target")]
    pub target: String,
    /// Later overlays win over earlier ones and over the base.
    #[serde(default)]
    pub overlay: Vec<OverlayConfig>,
    /// Run in order after the overlays, inside the tree.
    #[serde(default)]
    pub step: Vec<DeriveStep>,
}

fn default_derive_target() -> String {
    "build/tree".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayConfig {
    pub path: String,
    /// Only overlay files whose base counterpart exists. The safety net for
    /// translation mirrors: an output whose source upstream deleted is skipped
    /// and reported instead of haunting the tree.
    #[serde(default)]
    pub require_base: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DeriveStep {
    /// Apply a unified diff (project-root-relative path) with `git apply`.
    /// Files it touches are materialized from links into real copies first,
    /// so a patch can never write through into an overlay or the base.
    Patch { file: String },
    /// Run a shell command with the tree as its working directory and
    /// `YEOKJA_ROOT` pointing back at the project root.
    Generate { command: String },
}

/// The `[build]` section: one anonymous target, or several named ones
/// (`[build.html]`, `[build.pdf]`) selected with `yeokja build <name>`.
/// One tree serves them all — each target is just a different command run
/// inside it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BuildSection {
    /// `[build]` carrying `command` directly.
    Single(BuildConfig),
    /// Sub-tables keyed by target name.
    Named(BTreeMap<String, BuildConfig>),
}

impl BuildSection {
    /// The target `name` designates, or the only target when `name` is absent.
    /// Errors name the available targets so the caller can print them as-is.
    pub fn select(&self, name: Option<&str>) -> Result<&BuildConfig, String> {
        let available = |targets: &BTreeMap<String, BuildConfig>| {
            targets.keys().cloned().collect::<Vec<_>>().join(", ")
        };
        match (self, name) {
            (BuildSection::Single(build), None) => Ok(build),
            (BuildSection::Single(_), Some(name)) => Err(format!(
                "[build] defines a single unnamed target; there is no target named {name}"
            )),
            (BuildSection::Named(targets), None) => match targets.len() {
                0 => Err("[build] defines no targets".to_string()),
                1 => Ok(targets.values().next().unwrap()),
                _ => Err(format!(
                    "[build] defines several targets; pick one of: {}",
                    available(targets)
                )),
            },
            (BuildSection::Named(targets), Some(name)) => targets.get(name).ok_or_else(|| {
                format!(
                    "no build target named {name} (available: {})",
                    available(targets)
                )
            }),
        }
    }
}

// `deny_unknown_fields` keeps the untagged forms unambiguous: without it,
// `[build] command = ...` next to `[build.pdf]` would match Single and
// silently drop the named target.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildConfig {
    /// Shell command run inside the assembled tree, `YEOKJA_ROOT` set.
    pub command: String,
    /// Tree-relative paths copied (dereferencing links) into `dist` after a
    /// successful build.
    #[serde(default)]
    pub outputs: Vec<String>,
    #[serde(default = "default_dist")]
    pub dist: String,
}

fn default_dist() -> String {
    "dist".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSettings {
    pub source_lang: String,
    pub target_lang: String,
    #[serde(default = "default_glossary_path")]
    pub glossary: String,
    /// The generated term base (see `glossary::TermsFile`), read beneath
    /// `glossary`. Absent file means no term base.
    #[serde(default = "default_terms_path")]
    pub terms: String,
    /// Directory collecting `.yeokja.json` state files, mirroring each source's
    /// project-relative path. Absent keeps the sidecar-next-to-source layout.
    /// Lets the source tree (e.g. a git submodule) stay pristine.
    #[serde(default)]
    pub state_dir: Option<String>,
    /// Whether a glossary term also matches its regular English plural
    /// (`huge page` for "huge pages"; see `glossary::plural_forms`). Off by
    /// default: turning it on makes more segments use a term, and each of
    /// those is glossary-stale until adopted or retranslated.
    #[serde(default)]
    pub glossary_plurals: bool,
    /// Whether the underscores of an emphasis around a glossary term are
    /// markup rather than part of a longer word, so `_typing context_` uses
    /// `typing context` (see `glossary::emphasis_underscores`). Off by
    /// default for the same reason as `glossary_plurals`: turning it on makes
    /// more segments use a term, and each of those is glossary-stale until
    /// adopted or retranslated.
    #[serde(default)]
    pub glossary_emphasis: bool,
}

fn default_glossary_path() -> String {
    "glossary.toml".to_string()
}

fn default_terms_path() -> String {
    "terms.toml".to_string()
}

// `deny_unknown_fields`: a misspelt option (`definition_list = true`) must
// fail the load rather than leave the source read with the defaults.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceConfig {
    pub path: String,
    pub pattern: String,
    /// Source-relative glob patterns omitted from directory-wide discovery.
    /// An explicitly requested file can still be translated, which keeps this
    /// a selection aid rather than an access-control mechanism.
    #[serde(default)]
    pub exclude: Vec<String>,
    pub parser: String,
    /// Parser-owned generated syntax data. Required by parsers such as Verso
    /// whose authoritative grammar runs in an external toolchain.
    #[serde(default)]
    pub parser_manifest: Option<String>,
    pub output: String,
    /// Exchange inline markup with the model as numbered tags and let a
    /// serializer write the Markdown back (see the inline-tag-transport
    /// design). Supported by the parsers in [`INLINE_TAG_PARSERS`].
    #[serde(default)]
    pub inline_tags: bool,
    /// `rmarkdown` only: regular expressions over the content of an inline
    /// code span (`r HideExample('1.1', 'Show Example Solution')`). Each
    /// capture group that matches is offered as a literal string; the rest of
    /// the span stays verbatim. Only spans outside offered prose are read —
    /// a span inside a translated sentence travels with the sentence.
    #[serde(default)]
    pub inline_code_captures: Vec<String>,
    /// `rmarkdown` and `hugo` only: dotted key paths into the front matter
    /// (`summary.sentence`) whose values are offered as paragraphs. `rmarkdown`
    /// offers them next to its built-in `title`, `subtitle` and
    /// `description`; `hugo` offers only these. In YAML a path is matched
    /// against the indentation structure: a top-level key, then a
    /// more-indented child key. An `&anchor` before the value stays outside
    /// the offered text; a block scalar (`|`, `>`) or an alias (`*name`) is
    /// not offered. In TOML (`hugo`) a path is the `[table]` header's keys
    /// and the line's dotted key; only one-line strings are offered.
    #[serde(default)]
    pub front_matter_keys: Vec<String>,
    /// `mkdocs` only: whether the site enables pymdownx.arithmatex, so that
    /// `$..$`, `$$..$$`, `\(..\)`, `\[..\]` and `\begin{..}..\end{..}` hold
    /// formulas. Absent means `true`. Set `false` for a site without it: a
    /// `$` is then a dollar sign, and neither the parser nor the checks look
    /// for math.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub math: Option<bool>,
    /// `mkdocs` only: whether the site enables Python-Markdown's `def_list`,
    /// so that a `:   definition` line under a term line is a definition
    /// list. Absent means `false`: the lines are one paragraph.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition_lists: Option<bool>,
}

/// The parsers whose sources may set `inline_tags`: the Markdown family whose
/// inline syntax the tag codec knows (CommonMark for mdBook, MyST, MDX, Pandoc
/// for R Markdown), and the XML vocabularies in [`XML_PARSERS`], which always
/// use them. A `mkdocs` source may too, when it reads no math (see
/// [`SourceConfig::supports_inline_tags`]).
pub const INLINE_TAG_PARSERS: &[&str] =
    &["markdown", "hugo", "myst", "mdx", "rmarkdown", "bikeshed", "xhtml", "cnxml", "pretext"];

/// The parsers that read [`SourceConfig::front_matter_keys`].
pub const FRONT_MATTER_KEY_PARSERS: &[&str] = &["rmarkdown", "hugo"];

/// The parsers that read an XML vocabulary (XHTML, OpenStax CNXML, PreTeXt).
/// Their sources always exchange inline markup as tags.
pub const XML_PARSERS: &[&str] = &["xhtml", "cnxml", "pretext"];

/// Every parser name a `[[sources]].parser` may hold. Must match the registry
/// in the `parsers` crate; an unknown name is a configuration error, since
/// silently falling back to Markdown would translate a document with the wrong
/// grammar (a PreTeXt book read as Markdown yields thousands of bogus segments).
pub const PARSER_NAMES: &[&str] = &[
    "asciidoc",
    "markdeep",
    "markdown",
    "hugo",
    "mdx",
    "rst",
    "pep",
    "pep_plaintext",
    "pep_text_block",
    "mil",
    "mathematics_in_lean",
    "latex",
    "tex",
    "latex-extended",
    "verso",
    "myst",
    "mkdocs",
    "rmarkdown",
    "bikeshed",
    "csv",
    "xhtml",
    "cnxml",
    "pretext",
];

impl SourceConfig {
    /// Whether this source exchanges inline markup as tags.
    pub fn uses_inline_tags(&self) -> bool {
        self.inline_tags || XML_PARSERS.contains(&self.parser.as_str())
    }

    /// Whether the inline tag codec reads this source: a parser in
    /// [`INLINE_TAG_PARSERS`], or `mkdocs` with `math = false` (the codec
    /// does not know arithmatex math).
    pub fn supports_inline_tags(&self) -> bool {
        INLINE_TAG_PARSERS.contains(&self.parser.as_str()) || (self.parser == "mkdocs" && !self.mkdocs_math())
    }

    /// Whether a `mkdocs` source reads math (`math`, on unless set `false`).
    pub fn mkdocs_math(&self) -> bool {
        self.math.unwrap_or(true)
    }

    /// Whether a `mkdocs` source reads definition lists (`definition_lists`).
    pub fn mkdocs_definition_lists(&self) -> bool {
        self.definition_lists.unwrap_or(false)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    #[serde(rename = "type")]
    pub provider_type: String,
    pub model: String,
    /// Codex reasoning effort; supported values depend on the selected model/CLI.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    /// Replace the Codex translation instructions. Evaluation keeps its own instructions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_prompt: Option<String>,
    #[serde(default)]
    pub api_key_env: Option<String>,
    #[serde(default)]
    pub base_url: Option<String>,
    #[serde(default)]
    pub prompt_template: Option<String>,
}

impl ProviderConfig {
    /// What a translation made with this provider records as its writer.
    pub fn translator(&self) -> crate::state::Translator {
        crate::state::Translator::model(&self.provider_type, &self.model)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_port")]
    pub port: u16,
}

fn default_port() -> u16 {
    3000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationConfig {
    #[serde(default = "default_max_retries")]
    pub max_retries: u32,
    #[serde(default = "default_auto_evaluate")]
    pub auto_evaluate: bool,
    /// Run the optional LLM-as-judge style evaluator in addition to the
    /// always-local glossary, link, format, and sentence-ending checks.
    #[serde(default = "default_style_evaluate")]
    pub style_evaluate: bool,
}

fn default_max_retries() -> u32 {
    3
}
fn default_auto_evaluate() -> bool {
    true
}
fn default_style_evaluate() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationConfig {
    /// Maximum block translations in flight at once, across all files. Each
    /// permit is held for a block's whole translate-evaluate-retry chain, so
    /// this caps concurrent provider requests rather than CPU use.
    #[serde(default = "default_concurrency")]
    pub concurrency: usize,
    /// Maximum number of pending segments from adjacent blocks to send in one
    /// provider request. Evaluation still runs per segment. A value of one
    /// preserves the original block-at-a-time behavior.
    #[serde(default = "default_batch_segments")]
    pub batch_segments: usize,
}

pub fn default_concurrency() -> usize {
    4
}
pub fn default_batch_segments() -> usize {
    1
}

/// A rule selecting which columns of which tables are translated.
///
/// Tables are matched by the text of their header row, not by position, so a
/// rule keeps working when a table moves or gains rows, and one rule covers
/// every table sharing that schema.
///
/// ```toml
/// [[tables]]
/// files = "chapters/*.asciidoc"
/// headers = ["Instruction", "Arguments", "Explanation"]
/// translate = ["Explanation"]
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableRule {
    /// Glob restricting the rule to matching source paths. Absent means every
    /// file.
    #[serde(default)]
    pub files: Option<String>,
    /// Header cells identifying the table. A table matches when its first row
    /// contains all of these, in order; extra columns are allowed.
    pub headers: Vec<String>,
    /// Match a table that has no parser-reported label row. This must be explicit;
    /// an accidentally empty `headers` list never broadens a rule on its own.
    #[serde(default)]
    pub headerless: bool,
    /// Columns to translate, named by header text or by 0-based index. Columns
    /// left out are kept verbatim. Mutually exclusive with `skip`.
    #[serde(default)]
    pub translate: Vec<ColumnRef>,
    /// Columns to keep verbatim; everything else is translated. Mutually
    /// exclusive with `translate`.
    #[serde(default)]
    pub skip: Vec<ColumnRef>,
}

/// A column named either by its header text or by 0-based index.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ColumnRef {
    Index(usize),
    Header(String),
}

impl ColumnRef {
    /// Whether this reference designates the column at `index` headed `header`.
    pub fn matches(&self, index: usize, header: Option<&str>) -> bool {
        match self {
            ColumnRef::Index(i) => *i == index,
            ColumnRef::Header(h) => header.is_some_and(|actual| actual.eq_ignore_ascii_case(h)),
        }
    }
}

impl TableRule {
    /// Whether `headers` (a table's first row) satisfies this rule's matcher.
    pub fn matches_headers(&self, headers: &[String]) -> bool {
        if self.headerless {
            return self.headers.is_empty() && headers.is_empty();
        }
        if self.headers.is_empty() {
            return false;
        }
        // Subsequence match in order, so extra columns do not break the rule.
        let mut wanted = self.headers.iter();
        let mut current = wanted.next();
        for actual in headers {
            if let Some(w) = current
                && actual.eq_ignore_ascii_case(w)
            {
                current = wanted.next();
            }
        }
        current.is_none()
    }

    /// Whether the column at `index` headed `header` should be translated.
    pub fn translates(&self, index: usize, header: Option<&str>) -> bool {
        if !self.translate.is_empty() {
            return self.translate.iter().any(|c| c.matches(index, header));
        }
        !self.skip.iter().any(|c| c.matches(index, header))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Parse error: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("Invalid config: {0}")]
    Invalid(String),
}

impl ProjectConfig {
    pub fn state_dir(&self) -> Option<&Path> {
        self.project.state_dir.as_deref().map(Path::new)
    }

    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        let content = std::fs::read_to_string(path)?;
        Self::from_toml(&content)
    }

    /// The source rule that owns `file`: the first whose directory holds it
    /// and whose pattern matches the rest of its path — the rule the parser
    /// registry uses to pick a parser.
    pub fn source_for(&self, file: &Path) -> Option<&SourceConfig> {
        let file = file.strip_prefix(".").unwrap_or(file);
        self.sources.iter().find(|source| {
            let dir = Path::new(&source.path);
            let dir = dir.strip_prefix(".").unwrap_or(dir);
            let Ok(rel) = file.strip_prefix(dir) else {
                return false;
            };
            glob::Pattern::new(&source.pattern).is_ok_and(|pattern| {
                pattern.matches_path_with(
                    rel,
                    glob::MatchOptions { require_literal_separator: true, ..glob::MatchOptions::new() },
                )
            })
        })
    }

    pub fn from_toml(content: &str) -> Result<Self, ConfigError> {
        let config: Self = toml::from_str(content)?;
        for source in &config.sources {
            if !PARSER_NAMES.contains(&source.parser.as_str()) {
                return Err(ConfigError::Invalid(format!(
                    "source {} names unknown parser {}; known parsers: {}",
                    source.path,
                    source.parser,
                    PARSER_NAMES.join(", ")
                )));
            }
            if !source.inline_code_captures.is_empty() && source.parser != "rmarkdown" {
                return Err(ConfigError::Invalid(format!(
                    "source {} sets inline_code_captures, which only the rmarkdown parser reads",
                    source.path
                )));
            }
            for pattern in &source.inline_code_captures {
                if let Err(error) = regex::Regex::new(pattern) {
                    return Err(ConfigError::Invalid(format!(
                        "source {} has an invalid inline_code_captures pattern {pattern:?}: {error}",
                        source.path
                    )));
                }
            }
            if !source.front_matter_keys.is_empty() && !FRONT_MATTER_KEY_PARSERS.contains(&source.parser.as_str()) {
                return Err(ConfigError::Invalid(format!(
                    "source {} sets front_matter_keys, which only the rmarkdown and hugo parsers read",
                    source.path
                )));
            }
            for (name, set) in [("math", source.math.is_some()), ("definition_lists", source.definition_lists.is_some())] {
                if set && source.parser != "mkdocs" {
                    return Err(ConfigError::Invalid(format!(
                        "source {} sets {name}, which only the mkdocs parser reads",
                        source.path
                    )));
                }
            }
            for path in &source.front_matter_keys {
                if path.split('.').any(str::is_empty) {
                    return Err(ConfigError::Invalid(format!(
                        "source {} has an invalid front_matter_keys path {path:?}: expected dotted keys like summary.sentence",
                        source.path
                    )));
                }
            }
        }
        for source in config.sources.iter().filter(|source| source.uses_inline_tags()) {
        if source.parser == "mkdocs" && !source.supports_inline_tags() {
            return Err(ConfigError::Invalid(format!(
                "source {} sets inline_tags, which a mkdocs source supports only with math = false",
                source.path
            )));
        }
        if !source.supports_inline_tags() {
            return Err(ConfigError::Invalid(format!(
                "source {} sets inline_tags, which supports the {} parsers only (not {})",
                source.path,
                INLINE_TAG_PARSERS.join(", "),
                source.parser
            )));
        }
        if config
            .provider
            .prompt_template
            .as_deref()
            .is_some_and(|template| !template.contains("{inline_tags}"))
        {
            return Err(ConfigError::Invalid(format!(
                "source {} sets inline_tags, so the custom prompt_template needs an {{inline_tags}} placeholder",
                source.path
            )));
        }
    }
        for (index, rule) in config.tables.iter().enumerate() {
            if rule.headerless && !rule.headers.is_empty() {
                return Err(ConfigError::Invalid(format!(
                    "table rule {index} sets both headerless = true and headers"
                )));
            }
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glossary_plurals_is_off_unless_the_project_asks() {
        let config = |project: &str| {
            ProjectConfig::from_toml(&format!(
                "[project]\nsource_lang = \"en\"\ntarget_lang = \"ko\"\n{project}\n[[sources]]\npath = \"book/\"\npattern = \"**/*.md\"\nparser = \"markdown\"\noutput = \"{{dir}}/{{stem}}.ko{{ext}}\"\n\n[provider]\ntype = \"anthropic\"\nmodel = \"m\"\n"
            ))
            .unwrap()
        };
        assert!(!config("").project.glossary_plurals);
        assert!(config("glossary_plurals = true\n").project.glossary_plurals);
    }

    #[test]
    fn glossary_emphasis_is_off_unless_the_project_asks() {
        let config = |project: &str| {
            ProjectConfig::from_toml(&format!(
                "[project]\nsource_lang = \"en\"\ntarget_lang = \"ko\"\n{project}\n[[sources]]\npath = \"book/\"\npattern = \"**/*.md\"\nparser = \"markdown\"\noutput = \"{{dir}}/{{stem}}.ko{{ext}}\"\n\n[provider]\ntype = \"anthropic\"\nmodel = \"m\"\n"
            ))
            .unwrap()
        };
        assert!(!config("").project.glossary_emphasis);
        assert!(config("glossary_emphasis = true\n").project.glossary_emphasis);
    }

    #[test]
    fn parse_full_config() {
        let toml = r#"
[project]
source_lang = "en"
target_lang = "ko"
glossary = "glossary.toml"

[[sources]]
path = "book/"
pattern = "**/*.md"
parser = "markdown"
parser_manifest = "syntax.json"
output = "{dir}/{stem}.ko{ext}"

[provider]
type = "anthropic"
model = "claude-sonnet-4-20250514"
api_key_env = "ANTHROPIC_API_KEY"

[server]
port = 8080

[evaluation]
max_retries = 5
auto_evaluate = false
style_evaluate = false

[translation]
concurrency = 12
"#;
        let config = ProjectConfig::from_toml(toml).unwrap();
        assert_eq!(config.translation.as_ref().unwrap().concurrency, 12);
        assert_eq!(config.project.source_lang, "en");
        assert_eq!(config.project.target_lang, "ko");
        assert_eq!(config.sources.len(), 1);
        assert_eq!(config.sources[0].parser, "markdown");
        assert_eq!(
            config.sources[0].parser_manifest.as_deref(),
            Some("syntax.json")
        );
        assert_eq!(config.provider.provider_type, "anthropic");
        assert_eq!(config.server.unwrap().port, 8080);
        let evaluation = config.evaluation.unwrap();
        assert_eq!(evaluation.max_retries, 5);
        assert!(!evaluation.auto_evaluate);
        assert!(!evaluation.style_evaluate);
    }

    #[test]
    fn parse_minimal_config() {
        let toml = r#"
[project]
source_lang = "en"
target_lang = "ko"

[provider]
type = "openai_compatible"
model = "gpt-4o"
"#;
        let config = ProjectConfig::from_toml(toml).unwrap();
        assert_eq!(config.project.glossary, "glossary.toml");
        assert!(config.sources.is_empty());
        assert!(config.server.is_none());
        assert!(config.translation.is_none());
        assert!(config.state_dir().is_none());
    }

    #[test]
    fn parse_derive_and_build() {
        let toml = r#"
[project]
source_lang = "en"
target_lang = "ko"

[provider]
type = "claude_code"
model = "claude-sonnet-5"

[derive]
base = "upstream"

[[derive.overlay]]
path = "ko"
require_base = true

[[derive.overlay]]
path = "assets"

[[derive.step]]
kind = "patch"
file = "patches/fix.patch"

[[derive.step]]
kind = "generate"
command = "echo hi > marker.txt"

[build]
command = "make html"
outputs = ["site"]
"#;
        let config = ProjectConfig::from_toml(toml).unwrap();
        let derive = config.derive.unwrap();
        assert_eq!(derive.base, "upstream");
        assert_eq!(derive.target, "build/tree");
        assert_eq!(derive.overlay.len(), 2);
        assert!(derive.overlay[0].require_base);
        assert!(!derive.overlay[1].require_base);
        assert!(
            matches!(&derive.step[0], DeriveStep::Patch { file } if file == "patches/fix.patch")
        );
        assert!(matches!(&derive.step[1], DeriveStep::Generate { .. }));
        let build = config.build.unwrap();
        let target = build.select(None).unwrap();
        assert_eq!(target.outputs, vec!["site"]);
        assert_eq!(target.dist, "dist");
        assert!(build.select(Some("pdf")).is_err());
    }

    #[test]
    fn parse_named_build_targets() {
        let toml = r#"
[project]
source_lang = "en"
target_lang = "ko"

[provider]
type = "claude_code"
model = "claude-sonnet-5"

[build.html]
command = "make html"
outputs = ["site"]

[build.pdf]
command = "make pdf"
outputs = ["book.pdf"]
"#;
        let config = ProjectConfig::from_toml(toml).unwrap();
        let build = config.build.unwrap();
        assert_eq!(build.select(Some("html")).unwrap().outputs, vec!["site"]);
        assert_eq!(build.select(Some("pdf")).unwrap().outputs, vec!["book.pdf"]);
        // Several targets: the caller must name one, and a wrong name lists them.
        assert!(build.select(None).unwrap_err().contains("html, pdf"));
        assert!(
            build
                .select(Some("epub"))
                .unwrap_err()
                .contains("html, pdf")
        );
    }

    #[test]
    fn lone_named_build_target_needs_no_name() {
        let toml = r#"
[project]
source_lang = "en"
target_lang = "ko"

[provider]
type = "anthropic"
model = "claude-sonnet-5"

[build.html]
command = "make html"
"#;
        let config = ProjectConfig::from_toml(toml).unwrap();
        let build = config.build.unwrap();
        assert_eq!(build.select(None).unwrap().command, "make html");
    }

    #[test]
    fn mixed_build_forms_do_not_parse() {
        // An unnamed command next to a named target must be rejected, not
        // silently collapsed into the unnamed form.
        let toml = r#"
[project]
source_lang = "en"
target_lang = "ko"

[provider]
type = "anthropic"
model = "claude-sonnet-5"

[build]
command = "make html"

[build.pdf]
command = "make pdf"
"#;
        assert!(ProjectConfig::from_toml(toml).is_err());
    }

    #[test]
    fn parse_state_dir() {
        let toml = r#"
[project]
source_lang = "en"
target_lang = "ko"
state_dir = "state"

[provider]
type = "anthropic"
model = "claude-sonnet-5"
"#;
        let config = ProjectConfig::from_toml(toml).unwrap();
        assert_eq!(config.state_dir(), Some(Path::new("state")));
    }

    #[test]
    fn translation_section_defaults_concurrency() {
        let toml = r#"
[project]
source_lang = "en"
target_lang = "ko"

[provider]
type = "anthropic"
model = "claude-sonnet-5"

[translation]
"#;
        let config = ProjectConfig::from_toml(toml).unwrap();
        let translation = config.translation.unwrap();
        assert_eq!(translation.concurrency, default_concurrency());
        assert_eq!(translation.batch_segments, default_batch_segments());
    }

    #[test]
    fn translation_section_reads_batch_segments() {
        let toml = r#"
[project]
source_lang = "en"
target_lang = "ko"

[provider]
type = "anthropic"
model = "claude-sonnet-5"

[translation]
batch_segments = 12
"#;
        let config = ProjectConfig::from_toml(toml).unwrap();
        assert_eq!(config.translation.unwrap().batch_segments, 12);
    }

    #[test]
    fn parse_explicit_headerless_table_rule() {
        let config = ProjectConfig::from_toml(
            r#"
[project]
source_lang = "en"
target_lang = "ko"

[provider]
type = "pi"
model = "gpt-5.6-sol"

[[tables]]
files = "upstream/development-tools/clinic/howto.rst"
headers = []
headerless = true
skip = [0, 1]
"#,
        )
        .unwrap();
        assert!(config.tables[0].headerless);
        assert!(config.tables[0].headers.is_empty());
    }

    #[test]
    fn reject_headerless_rule_with_named_headers() {
        let error = ProjectConfig::from_toml(
            r#"
[project]
source_lang = "en"
target_lang = "ko"

[provider]
type = "pi"
model = "gpt-5.6-sol"

[[tables]]
headers = ["Name"]
headerless = true
skip = [0]
"#,
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("sets both headerless = true and headers")
        );
    }

    fn inline_config(parser: &str, template: &str) -> String {
        format!(
            r#"
[project]
source_lang = "en"
target_lang = "ko"

[[sources]]
path = "upstream/src"
pattern = "**/*.md"
parser = "{parser}"
output = "ko/src/{{path}}"
inline_tags = true

[provider]
type = "claude_code"
model = "sonnet"
{template}
"#
        )
    }

    #[test]
    fn inline_tags_default_off_and_read_per_source() {
        let off = ProjectConfig::from_toml(
            r#"
[project]
source_lang = "en"
target_lang = "ko"

[[sources]]
path = "src"
pattern = "**/*.md"
parser = "markdown"
output = "ko/{path}"

[provider]
type = "claude_code"
model = "sonnet"
"#,
        )
        .unwrap();
        assert!(!off.sources[0].inline_tags);
        let on = ProjectConfig::from_toml(&inline_config("markdown", "")).unwrap();
        assert!(on.sources[0].inline_tags);
    }

    #[test]
    fn inline_tags_are_for_the_markdown_family_parsers() {
        for parser in ["markdown", "myst", "mdx"] {
            ProjectConfig::from_toml(&inline_config(parser, "")).unwrap();
        }
        let error = ProjectConfig::from_toml(&inline_config("rst", "")).unwrap_err();
        assert!(error.to_string().contains("inline_tags") && error.to_string().contains("mdx"), "{error}");
    }

    /// The tag codec does not read math, so a `mkdocs` source may use it
    /// only when it has none.
    #[test]
    fn mkdocs_inline_tags_need_math_off() {
        let error = ProjectConfig::from_toml(&inline_config("mkdocs", "")).unwrap_err();
        assert!(error.to_string().contains("math = false"), "{error}");
        let toml = inline_config("mkdocs", "").replace("inline_tags = true\n", "inline_tags = true\nmath = false\n");
        let config = ProjectConfig::from_toml(&toml).unwrap();
        assert!(config.sources[0].supports_inline_tags() && config.sources[0].uses_inline_tags());
        let plain = ProjectConfig::from_toml(&toml.replace("math = false\n", "").replace("inline_tags = true\n", "")).unwrap();
        assert!(!plain.sources[0].supports_inline_tags());
    }

    #[test]
    fn inline_tags_need_their_placeholder_in_a_custom_template() {
        let error =
            ProjectConfig::from_toml(&inline_config("markdown", "prompt_template = \"{segments}\"")).unwrap_err();
        assert!(error.to_string().contains("{inline_tags}"), "{error}");
        ProjectConfig::from_toml(&inline_config("markdown", "prompt_template = \"{inline_tags} {segments}\""))
            .unwrap();
    }

    #[test]
    fn xml_sources_always_use_inline_tags() {
        for parser in XML_PARSERS {
            let toml = inline_config(parser, "").replace("inline_tags = true\n", "");
            let config = ProjectConfig::from_toml(&toml).unwrap();
            assert!(!config.sources[0].inline_tags);
            assert!(config.sources[0].uses_inline_tags(), "{parser}");
            let error = ProjectConfig::from_toml(
                &inline_config(parser, "prompt_template = \"{segments}\"").replace("inline_tags = true\n", ""),
            )
            .unwrap_err();
            assert!(error.to_string().contains("{inline_tags}"), "{parser}: {error}");
        }
    }

    fn source_config(parser: &str, extra: &str) -> String {
        format!(
            r#"
[project]
source_lang = "en"
target_lang = "ko"

[[sources]]
path = "upstream"
pattern = "**/*.Rmd"
parser = "{parser}"
output = "ko/{{path}}"
{extra}

[provider]
type = "claude_code"
model = "sonnet"
"#
        )
    }

    #[test]
    fn unknown_parser_names_are_rejected() {
        let error = ProjectConfig::from_toml(&source_config("rmd", "")).unwrap_err();
        assert!(error.to_string().contains("unknown parser rmd"), "{error}");
        for parser in PARSER_NAMES {
            ProjectConfig::from_toml(&source_config(parser, "")).unwrap();
        }
    }

    #[test]
    fn inline_code_captures_are_for_rmarkdown_and_must_compile() {
        let captures = r#"inline_code_captures = ["^r Hide\\w+\\(\\s*\\S+,\\s*['\"](?P<t>[^'\"]+)['\"]"]"#;
        let config = ProjectConfig::from_toml(&source_config("rmarkdown", captures)).unwrap();
        assert_eq!(config.sources[0].inline_code_captures.len(), 1);
        let error = ProjectConfig::from_toml(&source_config("mkdocs", captures)).unwrap_err();
        assert!(error.to_string().contains("only the rmarkdown parser"), "{error}");
        let error =
            ProjectConfig::from_toml(&source_config("rmarkdown", "inline_code_captures = ['(unclosed']")).unwrap_err();
        assert!(error.to_string().contains("invalid inline_code_captures"), "{error}");
    }

    #[test]
    fn mkdocs_options_default_to_math_on_and_definition_lists_off() {
        let config = ProjectConfig::from_toml(&source_config("mkdocs", "")).unwrap();
        assert!(config.sources[0].mkdocs_math());
        assert!(!config.sources[0].mkdocs_definition_lists());
        let config = ProjectConfig::from_toml(&source_config("mkdocs", "math = false\ndefinition_lists = true")).unwrap();
        assert!(!config.sources[0].mkdocs_math());
        assert!(config.sources[0].mkdocs_definition_lists());
    }

    #[test]
    fn mkdocs_options_are_for_the_mkdocs_parser() {
        for option in ["math = false", "math = true", "definition_lists = true", "definition_lists = false"] {
            let error = ProjectConfig::from_toml(&source_config("markdown", option)).unwrap_err();
            let name = option.split(' ').next().unwrap();
            assert!(error.to_string().contains(name) && error.to_string().contains("mkdocs"), "{option}: {error}");
        }
    }

    /// A misspelt option would otherwise be dropped and the source read with
    /// the defaults.
    #[test]
    fn unknown_source_keys_are_rejected() {
        for typo in ["definition_list = true", "maths = false", "inline_tag = true"] {
            let error = ProjectConfig::from_toml(&source_config("mkdocs", typo)).unwrap_err();
            let name = typo.split(' ').next().unwrap();
            assert!(error.to_string().contains(name), "{typo}: {error}");
        }
    }

    #[test]
    fn front_matter_keys_are_for_rmarkdown_and_hugo_and_name_dotted_paths() {
        let keys = r#"front_matter_keys = ["summary.sentence", "summary.paragraph"]"#;
        for parser in ["rmarkdown", "hugo"] {
            let config = ProjectConfig::from_toml(&source_config(parser, keys)).unwrap();
            assert_eq!(config.sources[0].front_matter_keys, ["summary.sentence", "summary.paragraph"]);
        }
        let config = ProjectConfig::from_toml(&source_config("markdown", "")).unwrap();
        assert!(config.sources[0].front_matter_keys.is_empty());
        let error = ProjectConfig::from_toml(&source_config("markdown", keys)).unwrap_err();
        assert!(error.to_string().contains("only the rmarkdown and hugo parsers"), "{error}");
        for bad in ["\"\"", "\"summary.\"", "\".sentence\"", "\"a..b\""] {
            for parser in ["rmarkdown", "hugo"] {
                let error =
                    ProjectConfig::from_toml(&source_config(parser, &format!("front_matter_keys = [{bad}]"))).unwrap_err();
                assert!(error.to_string().contains("invalid front_matter_keys"), "{bad}: {error}");
            }
        }
    }

    #[test]
    fn hugo_sources_may_use_inline_tags() {
        let toml = source_config("hugo", "inline_tags = true");
        assert!(ProjectConfig::from_toml(&toml).unwrap().sources[0].uses_inline_tags());
    }

    #[test]
    fn source_for_matches_the_way_the_parser_is_chosen() {
        let config = ProjectConfig::from_toml(&inline_config("markdown", "")).unwrap();
        assert!(config.source_for(Path::new("upstream/src/a/b.md")).is_some());
        assert!(config.source_for(Path::new("./upstream/src/b.md")).is_some());
        assert!(config.source_for(Path::new("upstream/src/b.rst")).is_none());
        assert!(config.source_for(Path::new("upstream/other/b.md")).is_none());
    }
}
