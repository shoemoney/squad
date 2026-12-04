//! Static tournament presentation. M5 adapters supply committed values; no local ranking.
pub(crate) mod exchange;
pub(crate) mod paint;
pub(crate) mod progress;
pub(crate) mod votes;
use crate::fx::Palette;
use paint::{Painter, heading};
use ratatui::{buffer::Buffer, layout::Rect, style::Style};
use squad_protocol::{ContestId, ContestKind, GenericContestState};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entrant {
    pub nick: String,
    /// Persistent, authoritative marker, including eliminations in older rounds.
    pub eliminated: bool,
    pub trophies: u32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub nick: String,
    pub text: String,
    /// e.g. streaming, retry 2/3, forfeit. Supplied by the core.
    pub status: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ranking {
    pub peer_score: Option<String>,
    pub nick: String,
    pub score: i64,
    pub critique: String,
    pub eliminated: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Round {
    pub number: u32,
    pub remaining: usize,
    pub expanded: bool,
    pub replay: Option<String>,
    /// Stable participant order, independent of completion order.
    pub entries: Vec<Entry>,
    /// Accepted best-first order. Never sorted by the widget.
    pub ranking: Vec<Ranking>,
    pub peer_summary: Option<String>,
    pub peer_progress: Option<String>,
    pub vote_details: Vec<String>,
    pub elimination: Option<String>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TournamentView {
    pub id: Option<ContestId>,
    pub prompt: String,
    pub state: String,
    pub reason: Option<String>,
    pub judge_model: String,
    pub jury_rule: Option<String>,
    pub honorary_judge: String,
    pub provider_details: Vec<String>,
    pub provider_details_expanded: bool,
    pub entrants: Vec<Entrant>,
    pub survivors: Vec<String>,
    pub current_round: u32,
    pub rounds: Vec<Round>,
    /// Committed final order, independent of displayed round scores.
    pub placements: Vec<String>,
    pub champion: Option<String>,
    pub expanded: bool,
    pub scroll: u16,
}
impl TournamentView {
    pub fn new(prompt: impl Into<String>, entrants: Vec<Entrant>) -> Self {
        Self {
            prompt: prompt.into(),
            entrants,
            expanded: true,
            ..Self::default()
        }
    }
    /// Generic M1 carrier adapter; typed artifacts can populate the plain fields in M5.
    pub fn apply_state(&mut self, state: &GenericContestState) -> bool {
        if state.kind != ContestKind::Tournament || self.id.is_some_and(|id| id != state.contest_id)
        {
            return false;
        }
        self.id = Some(state.contest_id);
        self.state = state.status.to_string();
        self.reason = state.terminal_reason.as_ref().map(ToString::to_string);
        true
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TournamentRects {
    pub banner: Rect,
    pub rounds: Vec<(u32, Rect)>,
    pub entries: Vec<(u32, String, Rect)>,
    pub rankings: Vec<(u32, String, Rect)>,
    pub eliminations: Vec<(String, Rect)>,
    pub champion: Rect,
}
impl TournamentView {
    pub fn champion_answer(&self) -> Option<&str> {
        let champion = self.champion.as_ref()?;
        self.rounds
            .iter()
            .rev()
            .filter(|r| !r.ranking.is_empty())
            .filter_map(|r| r.entries.iter().find(|e| &e.nick == champion))
            .next()
            .map(|answer| answer.text.as_str())
    }
    pub fn missing_votes(&self) -> String {
        self.rounds
            .iter()
            .filter_map(|r| r.peer_summary.as_deref())
            .filter_map(|s| {
                s.split_once("Missing votes: ")
                    .map(|(_, missing)| missing.trim().trim_matches('.').trim())
            })
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub fn peer_verdict(&self) -> Option<String> {
        if self.judge_model != "peers" {
            return None;
        }
        let winner = self.champion.as_ref()?;
        let round = self.rounds.iter().rev().find(|r| !r.ranking.is_empty())?;
        let winning = round.ranking.iter().find(|r| &r.nick == winner)?;
        let opponent = round.ranking.iter().find(|r| &r.nick != winner)?;
        Some(format!(
            "Champion: @{winner} {} over @{} {} · participants judging",
            winning.peer_score.as_deref().unwrap_or("—"),
            opponent.nick,
            opponent.peer_score.as_deref().unwrap_or("forfeit")
        ))
    }
}
/// Renders a complete effects-off view and returns only visible effect anchors.
pub fn render(
    view: &TournamentView,
    area: Rect,
    buf: &mut Buffer,
    palette: &Palette,
) -> TournamentRects {
    let mut p = Painter::new(area, buf, view.scroll);
    let mut rects = TournamentRects {
        banner: p.text(
            &format!(
                "{} TOURNAMENT · {}",
                if view.expanded { "▾" } else { "▸" },
                if view.judge_model == "peers" && view.state == "JUDGING" {
                    "PARTICIPANTS JUDGING"
                } else {
                    &view.state
                }
            ),
            heading(palette),
        ),
        ..Default::default()
    };
    if !view.expanded {
        return rects;
    }

    p.text(&view.prompt, Style::default());
    let mut facts = vec![];
    if !view.judge_model.is_empty() {
        facts.push(if view.judge_model == "peers" {
            squad_protocol::tournament_peer_jury(&view.honorary_judge, None)
        } else {
            format!("Judge {}", view.judge_model)
        });
    }
    if view.current_round > 0 {
        facts.push(format!("round {}", view.current_round));
    }
    if !view.survivors.is_empty() {
        facts.push(format!("survivors {}", view.survivors.join(", ")));
    }
    if !facts.is_empty() {
        p.text(&facts.join(" · "), Style::default());
    }
    for (i, entrant) in view
        .entrants
        .iter()
        .enumerate()
        .filter(|_| view.judge_model != "peers")
    {
        let r = p.text(
            &format!(
                "@{}{}{}",
                entrant.nick,
                if entrant.trophies > 0 {
                    format!(" · trophies {}", entrant.trophies)
                } else {
                    String::new()
                },
                if entrant.eliminated {
                    " · ELIMINATED"
                } else {
                    ""
                }
            ),
            Style::default().fg(palette.member(&entrant.nick, i)),
        );
        if entrant.eliminated && !r.is_empty() {
            rects.eliminations.push((entrant.nick.clone(), r));
        }
    }
    if !view.provider_details.is_empty() {
        p.text(
            "Provider diagnostics · F7 show/hide details",
            heading(palette),
        );
        if view.provider_details_expanded {
            for diagnostic in &view.provider_details {
                p.text(diagnostic, Style::default());
            }
        }
    }
    for round in &view.rounds {
        let label = if round.remaining == 2 {
            "FINAL".into()
        } else {
            format!("ROUND {} · {} REMAIN", round.number, round.remaining)
        };
        let r = p.text(
            &format!("{} {label}", if round.expanded { "▾" } else { "▸" }),
            heading(palette),
        );
        if !r.is_empty() {
            rects.rounds.push((round.number, r));
        }
        if !round.expanded {
            for entry in round
                .entries
                .iter()
                .filter(|entry| entry.status == "forfeit")
            {
                p.text(&entry.text, Style::default());
            }
        }
        if !round.expanded && view.judge_model != "peers" {
            continue;
        }
        if let Some(replay) = &round.replay {
            p.text(&format!("ROUND REPLAY · {replay}"), Style::default());
        }
        if let Some(progress) = &round.peer_progress {
            p.text(progress, heading(palette));
            if round.expanded {
                for detail in &round.vote_details {
                    p.text(detail, Style::default());
                }
            }
        }
        if let Some(summary) = &round.peer_summary {
            p.text(summary, Style::default());
        }
        if view.judge_model == "peers" {
            for (i, rank) in round.ranking.iter().enumerate() {
                if round.expanded {
                    p.text("", Style::default());
                }
                let r = p.text(
                    &format!(
                        "Round {} · @{} · {}{}",
                        round.number,
                        rank.nick,
                        votes::score(rank).unwrap_or_else(|| "forfeit".into()),
                        if rank.eliminated {
                            " · ELIMINATED"
                        } else {
                            ""
                        }
                    ),
                    heading(palette),
                );
                if !r.is_empty() {
                    rects.rankings.push((round.number, rank.nick.clone(), r));
                    if rank.eliminated {
                        rects.eliminations.push((rank.nick.clone(), r));
                    }
                }
                if round.expanded {
                    if let Some(entry) = round.entries.iter().find(|e| e.nick == rank.nick) {
                        p.text(
                            &entry.text,
                            Style::default().fg(palette.member(&rank.nick, i)),
                        );
                    }
                    p.text(&rank.critique, Style::default());
                }
            }
            if let Some(elimination) = &round.elimination {
                p.text(elimination, heading(palette));
            }
            if !round.ranking.is_empty() {
                continue;
            }
        }
        if view.judge_model == "peers" && !round.expanded && round.peer_progress.is_some() {
            continue;
        }
        for (i, entry) in round.entries.iter().enumerate() {
            let status = match entry.status.as_str() {
                "cut off" => "answer hit the length limit; saved part used for judging",
                "did not answer" => "no usable answer after a reminder; response kept for judging",
                other => other,
            };
            let r = p.text(
                &format!("@{} · {status}", entry.nick),
                Style::default().fg(palette.member(&entry.nick, i)),
            );
            if !r.is_empty() {
                rects.entries.push((round.number, entry.nick.clone(), r));
            }
            if view.judge_model != "peers" || round.expanded {
                p.text(&entry.text, Style::default());
            }
        }
        for (i, rank) in round.ranking.iter().enumerate() {
            let r = p.text(
                &format!(
                    "{}. @{} · {}{}",
                    i + 1,
                    rank.nick,
                    if let Some(score) = votes::score(rank) {
                        score
                    } else if rank.score == 0 {
                        "forfeit".into()
                    } else {
                        format!("score {}", rank.score)
                    },
                    if rank.eliminated {
                        " · ELIMINATED"
                    } else {
                        ""
                    }
                ),
                heading(palette),
            );
            if !r.is_empty() {
                rects.rankings.push((round.number, rank.nick.clone(), r));
            }
            p.text(&rank.critique, Style::default());
        }
    }
    if let Some(champion) = &view.champion {
        rects.champion = p.text(
            &view
                .peer_verdict()
                .unwrap_or_else(|| format!("CHAMPION · @{champion}")),
            heading(palette),
        );
    }
    if view.champion.is_some() {
        p.text("Champion's final answer", heading(palette));
        p.text(
            view.champion_answer().unwrap_or("Did not answer"),
            Style::default(),
        );
    }
    if let Some(rule) = &view.jury_rule
        && rule != "mean"
        && rule != "median"
    {
        p.text(&format!("Decision: {rule}"), heading(palette));
    }
    if !view.placements.is_empty() {
        p.text("FINAL PLACEMENTS", heading(palette));
    }
    for (i, nick) in view.placements.iter().enumerate() {
        p.text(&format!("{}. @{nick}", i + 1), Style::default());
    }
    if let Some(reason) = &view.reason {
        p.text(reason, Style::default());
    }
    rects
}
