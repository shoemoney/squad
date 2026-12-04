//! Enter distinguishes a proven admission step from an approval or ordinary work.
use squad_protocol::{DebateEstimate, FollowupMode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriceClass {
    Free,
    Paid,
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepairMode {
    TournamentEntry,
    Saved(FollowupMode),
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuoteState {
    Missing,
    MatchedInsideLimit,
    MatchedOutsideLimit,
    Unmatched,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnterPolicy {
    Navigate,
    ApproveInsideLimit,
    Back,
}

pub(crate) fn cost_is_valid(cost: &DebateEstimate) -> bool {
    [cost.estimated_usd, cost.reserved_usd, cost.remaining_usd]
        .into_iter()
        .all(|amount| amount.is_finite() && amount >= 0.0)
}

impl QuoteState {
    /// Classify the matched quote using the same ceiling shown in the review.
    pub(crate) fn matched(cost: &DebateEstimate, limit: f64) -> Self {
        if limit.is_finite()
            && limit > 0.0
            && cost_is_valid(cost)
            && cost.estimated_usd <= limit
            && cost.reserved_usd <= limit
            && cost.reserved_usd <= cost.remaining_usd
        {
            Self::MatchedInsideLimit
        } else {
            Self::MatchedOutsideLimit
        }
    }

    // A frozen review can only approve or go back. A proven repair may also
    // navigate to a fresh review without approving the current quote.
    pub(crate) fn enter_policy(self, allow_navigation: bool) -> EnterPolicy {
        match self {
            Self::MatchedInsideLimit => EnterPolicy::ApproveInsideLimit,
            Self::Missing | Self::MatchedOutsideLimit | Self::Unmatched if allow_navigation => {
                EnterPolicy::Navigate
            }
            _ => EnterPolicy::Back,
        }
    }
}

/// `called_models` contains the resolved executors, including required judges,
/// not every seat in the room. Unknown or replacement-dependent bindings fail
/// closed. Only the enumerated modes have a proven Core priced admission gate.
pub fn repair_enter_policy(
    mode: RepairMode,
    called_models: &[PriceClass],
    room: PriceClass,
    authority: QuoteState,
    blocked_action: bool,
) -> EnterPolicy {
    use EnterPolicy::*;
    use FollowupMode::*;
    use PriceClass::*;
    use QuoteState::*;
    if called_models.is_empty() || called_models.contains(&Unknown) || room == Unknown {
        return Back;
    }
    let execution = if called_models.contains(&Paid) {
        Paid
    } else {
        Free
    };
    if execution != room {
        return Back;
    }
    match mode {
        RepairMode::TournamentEntry => {
            if authority == Missing {
                Navigate
            } else {
                Back
            }
        }
        RepairMode::Saved(BlowItUp | NegativeNancy | Forge | Prd | Grill | TournamentRematch) => {
            authority.enter_policy(authority == Missing || blocked_action)
        }
        // Patch/Ask queue ordinary replies, DebateRematch collects unpriced
        // candidate answers, and RepeatOriginal can replay ordinary messages.
        RepairMode::Saved(Patch | Ask | DebateRematch | RepeatOriginal) | RepairMode::Unknown => {
            Back
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_mode_class_authority_and_blocked_state_has_an_explicit_enter_result() {
        use EnterPolicy::{ApproveInsideLimit as A, Back as B, Navigate as N};
        use FollowupMode::*;
        use PriceClass::*;
        use QuoteState::*;
        // Columns: missing, matched inside, matched outside, unmatched.
        // Rows explicitly state the expected direct and blocked-repair results.
        let modes = [
            (RepairMode::TournamentEntry, [N, B, B, B], [N, B, B, B]),
            (RepairMode::Saved(BlowItUp), [N, A, B, B], [N, A, N, N]),
            (RepairMode::Saved(NegativeNancy), [N, A, B, B], [N, A, N, N]),
            (RepairMode::Saved(Forge), [N, A, B, B], [N, A, N, N]),
            (RepairMode::Saved(Prd), [N, A, B, B], [N, A, N, N]),
            (RepairMode::Saved(Grill), [N, A, B, B], [N, A, N, N]),
            (
                RepairMode::Saved(TournamentRematch),
                [N, A, B, B],
                [N, A, N, N],
            ),
            (RepairMode::Saved(Patch), [B, B, B, B], [B, B, B, B]),
            (RepairMode::Saved(Ask), [B, B, B, B], [B, B, B, B]),
            (RepairMode::Saved(DebateRematch), [B, B, B, B], [B, B, B, B]),
            (
                RepairMode::Saved(RepeatOriginal),
                [B, B, B, B],
                [B, B, B, B],
            ),
            (RepairMode::Unknown, [B, B, B, B], [B, B, B, B]),
        ];
        // Mixed entrants + a paid judge are paid. Missing executors never
        // establish either class, even alongside a known paid model.
        let models: &[(&[PriceClass], PriceClass)] = &[
            (&[Free], Free),
            (&[Free, Free, Free], Free),
            (&[Paid], Paid),
            (&[Paid, Paid], Paid),
            (&[Free, Free, Free, Paid], Paid),
            (&[Unknown], Unknown),
            (&[Paid, Unknown], Unknown),
            (&[], Unknown),
        ];
        for (mode, direct, blocked) in modes {
            for &(called, class) in models {
                for room in [Free, Paid, Unknown] {
                    for (index, quote) in
                        [Missing, MatchedInsideLimit, MatchedOutsideLimit, Unmatched]
                            .into_iter()
                            .enumerate()
                    {
                        for (is_blocked, results) in [(false, direct), (true, blocked)] {
                            let expected = if class == Unknown || room == Unknown || class != room {
                                B
                            } else {
                                results[index]
                            };
                            assert_eq!(
                                repair_enter_policy(mode, called, room, quote, is_blocked),
                                expected,
                                "{mode:?} called={called:?} room={room:?} authority={quote:?} blocked={is_blocked}"
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn execution_bindings_include_required_judges_but_not_unused_paid_seats() {
        use crate::{app::App, fx::TerminalCaps};
        use squad_protocol::{Actor, EventId, RecoveryAction, RecoveryOption, SavedFollowup};
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        app.session.snapshot.models = ["free0","free1","free2","unusedpaid","judge"].into_iter().map(|nick| {
            let price = if nick.starts_with("free") { "0" } else { "0.000001" };
            serde_json::from_value(serde_json::json!({"nick":nick,"requestedSlug":format!("fixture/{nick}"),"resolvedSlug":format!("fixture/{nick}"),"contextLength":1000000,"pricing":{"prompt":price,"completion":price},"resolvedAt":"2026-12-01T00:00:00Z"})).unwrap()
        }).collect();
        let mut source = SavedFollowup {
            mode: FollowupMode::Prd,
            question: EventId::new(),
            plan: None,
            final_entries: vec![],
            findings: vec![],
            participants: ["free0", "free1", "free2"]
                .map(|nick| nick.parse().unwrap())
                .into(),
            leader: Some("free0".parse().unwrap()),
            summary: true,
            prd_staged: false,
            prd_free_roster: false,
        };
        // Core role contracts: Nancy and Grill never call the room judge;
        // all four judged stages include that paid binding, including peers.
        for (mode, expected) in [
            (FollowupMode::BlowItUp, EnterPolicy::Navigate),
            (FollowupMode::Forge, EnterPolicy::Navigate),
            (FollowupMode::Prd, EnterPolicy::Navigate),
            (FollowupMode::TournamentRematch, EnterPolicy::Navigate),
            (FollowupMode::NegativeNancy, EnterPolicy::Back),
            (FollowupMode::Grill, EnterPolicy::Back),
        ] {
            source.mode = mode;
            let option = RecoveryOption {
                key: "1".into(),
                label: "Review step".into(),
                selected: true,
                action: RecoveryAction::Submit,
                draft: Some(serde_json::to_string(&source).unwrap()),
                entry_tokens: None,
            };
            assert_eq!(
                super::super::repair_enter_decision(&app, &option),
                expected,
                "{mode:?}"
            );
        }
        source.mode = FollowupMode::Ask;
        source.participants.push("unusedpaid".parse().unwrap());
        assert_eq!(
            super::super::called_models(&app, &source),
            vec![PriceClass::Free]
        );
        source.leader = Some("unusedpaid".parse().unwrap());
        assert_eq!(
            super::super::called_models(&app, &source),
            vec![PriceClass::Paid]
        );
        source.mode = FollowupMode::Patch;
        assert_eq!(
            super::super::called_models(&app, &source),
            vec![PriceClass::Unknown],
            "replacement depends on Core's failed-author history"
        );
        source.mode = FollowupMode::Prd;
        source.participants.pop();
        source.leader = Some("free0".parse().unwrap());
        source.prd_free_roster = true;
        assert!(
            super::super::called_models(&app, &source)
                .iter()
                .all(|class| *class == PriceClass::Free),
            "Core freezes a free participant as PRD judge"
        );
        app.session
            .snapshot
            .models
            .retain(|model| model.nick != Actor::Judge);
        source.prd_free_roster = false;
        assert!(
            super::super::called_models(&app, &source).contains(&PriceClass::Unknown),
            "a missing required judge is not a proven paid/free binding"
        );
    }
}
