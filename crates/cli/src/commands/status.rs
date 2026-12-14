use anyhow::Result;
use std::collections::BTreeMap;
use std::path::Path;
use yeokja_core::change::SegmentStatus;
use yeokja_core::project::ProjectContext;
use yeokja_core::state::{SegmentState, Translator, TranslatorTally, tally_translators};
use yeokja_translate::orchestrator::{collect_files, scan_file};

pub fn run(path: &str, check: bool, models: bool) -> Result<()> {
    let ctx = ProjectContext::load()?;
    let parser_factory = super::parser_factory();

    let files = collect_files(Path::new(path), &ctx.config)?;

    let mut total = 0usize;
    let mut translated = 0usize;
    let mut pending = 0usize;
    let mut stale = 0usize;
    let mut glossary_stale = 0usize;
    let mut context_changed = 0usize;
    let mut stored: Vec<SegmentState> = Vec::new();

    for file_path in &files {
        tracing::debug!(file = %file_path.display(), "Processing file");
        let (_, reconciled) = scan_file(file_path, &ctx.config, &ctx.glossary, &parser_factory)?;

        for rs in &reconciled {
            total += 1;
            match rs.status {
                SegmentStatus::Translated => translated += 1,
                SegmentStatus::Pending => pending += 1,
                SegmentStatus::Stale => stale += 1,
                SegmentStatus::GlossaryStale => glossary_stale += 1,
                SegmentStatus::ContextChanged => context_changed += 1,
            }
        }
        if models {
            stored.extend(reconciled.into_iter().map(|rs| rs.state));
        }
    }

    println!("Translation Status for: {}", path);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Files:            {}", files.len());
    println!("Total segments:   {}", total);
    println!("Translated:       {} ({:.1}%)", translated, percent(translated, total));
    println!("Pending:          {}", pending);
    println!("Stale:            {}", stale);
    println!("Glossary stale:   {}", glossary_stale);
    println!("Context changed:  {}", context_changed);
    if models {
        println!("Translated by:");
        for line in translator_lines(&tally_translators(&stored)) {
            println!("  {line}");
        }
    }

    // The CI gate: publishing a build with untranslated segments would
    // silently ship English prose in the translated edition. Orphans are
    // deliberately not counted — a kept orphan (a chapter upstream may
    // revive) is not untranslated work.
    if check && pending + stale + glossary_stale + context_changed > 0 {
        anyhow::bail!(
            "{} segment(s) still need translation",
            pending + stale + glossary_stale + context_changed
        );
    }

    // Orphans are project-wide (they have no source to fall under `path`),
    // so they are reported regardless of the filter.
    let orphans =
        yeokja_translate::orchestrator::match_orphans(&files, &ctx.config, &parser_factory)?;
    if !orphans.is_empty() {
        println!("Orphaned state:   {}", orphans.len());
        for report in &orphans {
            match &report.renamed_to {
                Some(to) => println!(
                    "  {} → looks renamed to {}; `yeokja translate` will adopt it",
                    report.orphan.expected_source.display(),
                    to.display()
                ),
                None => println!(
                    "  {} (state kept at {})",
                    report.orphan.expected_source.display(),
                    report.orphan.state_path.display()
                ),
            }
        }
    }

    Ok(())
}

fn percent(part: usize, total: usize) -> f64 {
    if total == 0 { 0.0 } else { (part as f64 / total as f64) * 100.0 }
}

/// One line per writer of the stored translations, largest share first: who,
/// how many segments, and the days its first and last translation were made.
/// Translations that record no writer come last, as `unrecorded`: for those
/// the model has to be read from the project's git history.
fn translator_lines(tallies: &BTreeMap<Option<Translator>, TranslatorTally>) -> Vec<String> {
    let mut rows: Vec<(&Option<Translator>, &TranslatorTally)> = tallies.iter().collect();
    rows.sort_by_key(|(translator, tally)| (translator.is_none(), std::cmp::Reverse(tally.segments)));
    let names: Vec<String> = rows
        .iter()
        .map(|(translator, _)| translator.as_ref().map_or("unrecorded".to_string(), Translator::to_string))
        .collect();
    let width = names.iter().map(|name| name.chars().count()).max().unwrap_or(0);
    rows.iter()
        .zip(&names)
        .map(|((_, tally), name)| {
            let day = |at: Option<chrono::DateTime<chrono::Utc>>| at.map_or("?".to_string(), |at| at.format("%Y-%m-%d").to_string());
            format!("{name:<width$}  {:>7}  {} .. {}", tally.segments, day(tally.first), day(tally.last))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translators_are_listed_largest_first_with_unrecorded_last() {
        let at = |day: &str| Some(format!("{day}T12:00:00Z").parse().unwrap());
        let tallies = BTreeMap::from([
            (None, TranslatorTally { segments: 900, first: at("2026-01-02"), last: at("2026-03-04") }),
            (
                Some(Translator::model("claude_code", "claude-opus-5-5")),
                TranslatorTally { segments: 40, first: at("2026-12-13"), last: at("2026-12-13") },
            ),
            (Some(Translator::source()), TranslatorTally { segments: 7, first: None, last: None }),
        ]);
        assert_eq!(
            translator_lines(&tallies),
            [
                "claude_code / claude-opus-5-5       40  2026-12-13 .. 2026-12-13",
                "source                               7  ? .. ?",
                "unrecorded                         900  2026-01-02 .. 2026-03-04",
            ]
        );
    }
}
