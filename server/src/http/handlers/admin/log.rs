//! The tab „Protokoll“: admin actions, interventions of game masters and
//! player actions, newest first, filtered and paged on the server, and its
//! export as CSV (#170).

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use polis_core::Param;

use super::{admin, read};
use crate::game::audit::{self, Filter, Line};
use crate::game::{self};
use crate::models::User;

/// The filter of the page, as its query names it.
#[laravel::query]
pub struct LogQuery {
    pub rolle: Option<String>,
    pub wer: Option<String>,
    pub aktion: Option<String>,
    pub suche: Option<String>,
    pub von: Option<String>,
    pub bis: Option<String>,
    pub seite: Option<i64>,
}

impl LogQuery {
    fn filter(&self) -> Filter {
        let text = |value: &Option<String>| value.clone().unwrap_or_default().trim().to_owned();
        Filter {
            role: text(&self.rolle),
            actor: text(&self.wer),
            action: text(&self.aktion),
            text: text(&self.suche),
            from: text(&self.von),
            until: text(&self.bis),
        }
    }

    fn page(&self) -> i64 {
        self.seite.unwrap_or(1).max(1)
    }
}

/// Shows one page of the log of the admin's round.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn index(auth: Auth<User>, Query(query): Query<LogQuery>) -> laravel::Result<Page> {
    let (user, round_id) = admin(&auth).await?;
    let round = game::load(round_id).await?;
    let rows = round.value(Param::AdminLogRows);
    let filter = query.filter();
    let page = query.page();
    let skip = (page - 1).saturating_mul(rows);
    let (lines, more) = audit::search(round_id, &filter, rows, skip).await?;
    // The read of this page shows up from the next one on...
    read(&user, round_id, "Protokoll").await?;
    Ok(inertia::render(
        "Admin/Protokoll",
        props! {
            lines => lines,
            filters => filter,
            page => page,
            per_page => rows,
            more => more,
        },
    ))
}

/// The lines that pass the filter as CSV, at most `admin.protocol_export_rows`;
/// the export itself is logged.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn export(auth: Auth<User>, Query(query): Query<LogQuery>) -> laravel::Result<Response> {
    let (user, round_id) = admin(&auth).await?;
    let round = game::load(round_id).await?;
    let filter = query.filter();
    let (lines, _) = audit::search(round_id, &filter, round.value(Param::AdminProtocolExportRows), 0).await?;
    audit::record(round_id, &user, "admin.export", "Protokoll", &filter.query()).await?;
    let name = format!("protokoll-runde-{}.csv", round.number);
    Ok(as_csv(&lines).with_headers([
        ("content-type", "text/csv; charset=utf-8".to_owned()),
        ("content-disposition", format!("attachment; filename=\"{name}\"")),
    ]))
}

/// The lines as CSV with `;` (as spreadsheets in German expect), a head row
/// and every cell quoted where needed.
#[must_use]
pub fn as_csv(lines: &[Line]) -> String {
    let mut table = String::from("Zeit;Rolle;Wer;Aktion;Betreff;Einzelheiten\n");
    for line in lines {
        let cells = [
            &line.when,
            &line.role,
            &line.actor,
            &line.action,
            &line.subject,
            &line.detail,
        ];
        table.push_str(&cells.iter().map(|cell| cell_of(cell)).collect::<Vec<_>>().join(";"));
        table.push('\n');
    }
    table
}

/// One cell: a leading `=`, `+`, `-` or `@` is defused so a spreadsheet
/// does not run it as a formula; `;`, quotes and line breaks are quoted.
#[must_use]
pub fn cell_of(text: &str) -> String {
    let defused = if text.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{text}")
    } else {
        text.to_owned()
    };
    if defused.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", defused.replace('"', "\"\""))
    } else {
        defused
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cell_is_quoted_and_never_a_formula() {
        assert_eq!(cell_of("Lea"), "Lea");
        assert_eq!(cell_of("=HYPERLINK(1)"), "'=HYPERLINK(1)");
        assert_eq!(cell_of("+1"), "'+1");
        assert_eq!(cell_of("-1"), "'-1");
        assert_eq!(cell_of("@sum"), "'@sum");
        assert_eq!(cell_of("\t=1"), "'\t=1");
        assert_eq!(cell_of("\r=1"), "\"'\r=1\"");
        assert_eq!(cell_of("a;b"), "\"a;b\"");
        assert_eq!(cell_of("er sagt \"ja\""), "\"er sagt \"\"ja\"\"\"");
        assert_eq!(cell_of("zwei\nZeilen"), "\"zwei\nZeilen\"");
    }

    #[test]
    fn the_csv_has_a_head_and_one_row_per_line() {
        let line = Line {
            key: "e1".to_owned(),
            when: "2026-12-16 21:00:00 UTC".to_owned(),
            role: "spieler".to_owned(),
            actor: "Lea".to_owned(),
            action: "Bau".to_owned(),
            subject: "Spieler 1".to_owned(),
            detail: "Mine".to_owned(),
        };
        assert_eq!(
            as_csv(&[line]),
            "Zeit;Rolle;Wer;Aktion;Betreff;Einzelheiten\n2026-12-16 21:00:00 UTC;spieler;Lea;Bau;Spieler 1;Mine\n"
        );
    }
}
